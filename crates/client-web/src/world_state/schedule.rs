//! Run each browser callback to completion, preserving socket and input order.
//! Only animation frames supply elapsed time and advance locomotion.
use super::{
    ActiveZoneState, ClientWorld, Cue, FreePlayer, HudState, Intent, MovementState, Reply, SpaceId,
    StateMut, actors, tactics,
};
use bevy_ecs::{prelude::*, schedule::SingleThreadedExecutor};
#[derive(Clone, Copy)]
enum AudioCue {
    World(Cue),
    Step(kernel::SurfaceKind),
    SpellCast,
}

#[derive(Clone, Copy)]
enum VfxCue {
    Impact(tactics::Burst),
    Splash(bevy_math::Vec3),
    Running(super::Footprint),
}

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
enum ClientSet {
    Input,
    Network,
    Predict,
    ZoneTransition,
    Presentation,
    BusFlush,
}

#[derive(Message, Clone, Copy)]
enum ClientEvent {
    ZoneChanged { from: SpaceId, to: SpaceId },
    AudioCue(AudioCue),
    VfxSpawn(VfxCue),
    HudDirty,
}

#[derive(Resource, Default)]
struct InputQueue {
    intent: Option<(u64, Intent)>,
    dismiss: bool,
}

#[derive(Resource)]
pub(super) struct Prediction {
    player: FreePlayer,
    reply: Option<(Reply, u64)>,
    seconds: Option<f64>,
    pub(super) elapsed: Option<f32>,
    space: SpaceId,
    step: bool,
}

pub(super) fn install_client(world: &mut World, player: FreePlayer) {
    world.insert_resource(Prediction {
        space: player.space,
        player,
        reply: None,
        seconds: None,
        elapsed: None,
        step: false,
    });
    actors::populate(world);
    super::wildlife::populate(world);
    world.insert_resource(InputQueue::default());
    world.init_resource::<Messages<ClientEvent>>();
}

pub(super) fn build_client_schedule() -> Schedule {
    let mut schedule = Schedule::default();
    schedule.set_executor(SingleThreadedExecutor::new());
    schedule.configure_sets(
        (
            ClientSet::Input,
            ClientSet::Network,
            ClientSet::Predict,
            ClientSet::ZoneTransition,
            ClientSet::Presentation,
            ClientSet::BusFlush,
        )
            .chain(),
    );
    schedule.add_systems((
        apply_input.in_set(ClientSet::Input),
        reconcile_network.in_set(ClientSet::Network),
        predict_motion.in_set(ClientSet::Predict),
        zone_transition.in_set(ClientSet::ZoneTransition),
        (
            actors::sync_network_entities,
            actors::present_actors,
            super::wildlife::step_ambient_wildlife,
        )
            .chain()
            .in_set(ClientSet::Presentation)
            .before(present_frame),
        present_frame.in_set(ClientSet::Presentation),
        (dispatch, rotate).chain().in_set(ClientSet::BusFlush),
    ));
    schedule
}

fn apply_input(
    mut input: ResMut<InputQueue>,
    mut prediction: ResMut<Prediction>,
    mut state: StateMut,
) {
    if let Some((seq, intent)) = input.intent.take() {
        state.predict(&mut prediction.player, seq, &intent);
    }
    if std::mem::take(&mut input.dismiss)
        && state
            .combat
            .battle
            .as_ref()
            .is_some_and(|b| b.phase == proto::BattlePhase::Finished)
    {
        state.update_battle(&mut prediction.player, None);
    }
}

fn reconcile_network(
    mut prediction: ResMut<Prediction>,
    mut state: StateMut,
    mut writer: MessageWriter<ClientEvent>,
) {
    if let Some((reply, now)) = prediction.reply.take() {
        if matches!(reply, Reply::Welcome { .. } | Reply::BattleUpdate(_)) {
            state.combat.tactics.announced = now;
        }
        state.receive(&mut prediction.player, reply, now);
        if let Some(cue) = state.net.audio.take() {
            writer.write(ClientEvent::AudioCue(AudioCue::World(cue)));
        }
        writer.write(ClientEvent::HudDirty);
    }
}

fn predict_motion(
    mut prediction: ResMut<Prediction>,
    mut motion: ResMut<MovementState>,
    mut hud: ResMut<HudState>,
) {
    if let Some(seconds) = prediction.seconds.take() {
        hud.record_frame(seconds);
        prediction.elapsed = Some(motion.advance(&mut prediction.player, seconds));
    }
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy injects Res system parameters by value"
)]
fn zone_transition(
    mut prediction: ResMut<Prediction>,
    zone: Res<ActiveZoneState>,
    mut writer: MessageWriter<ClientEvent>,
) {
    let from = prediction.space;
    let to = zone.space;
    if from != to {
        prediction.space = to;
        writer.write(ClientEvent::ZoneChanged { from, to });
    }
}

fn present_frame(
    mut prediction: ResMut<Prediction>,
    mut state: StateMut,
    mut writer: MessageWriter<ClientEvent>,
) {
    if let Some(dt) = prediction.elapsed.take() {
        let old = (state.zone.poi, state.view().interaction());
        let (step, cast) = state.present(&prediction.player, dt);
        prediction.step = step;
        for (_, remaining) in &mut state.zone.splashes {
            *remaining = (*remaining - dt).max(0.);
        }
        for track in &mut state.zone.prints {
            track.remaining = (track.remaining - dt).max(0.);
        }
        if prediction.step {
            let surface = crate::audio::surface(&state.view());
            writer.write(ClientEvent::AudioCue(AudioCue::Step(surface)));
            if state.combat.battle.is_none() && !state.ui.reduced_motion {
                let h = &state.hero.local;
                if surface == kernel::SurfaceKind::Water {
                    writer.write(ClientEvent::VfxSpawn(VfxCue::Splash(h.pos)));
                }
                if state.motion.run && h.speed > 2.9 {
                    let side = if h.phase < std::f32::consts::PI {
                        0.13
                    } else {
                        -0.13
                    };
                    let (sin, cos) = h.yaw.sin_cos();
                    let pos = h.pos
                        + bevy_math::Vec3::new(
                            side * cos + 0.27 * sin,
                            0.,
                            0.27 * cos - side * sin,
                        );
                    writer.write(ClientEvent::VfxSpawn(VfxCue::Running(super::Footprint {
                        pos,
                        remaining: 0.86,
                        dust: surface == kernel::SurfaceKind::Stone,
                    })));
                }
            }
        }
        if cast {
            writer.write(ClientEvent::AudioCue(AudioCue::SpellCast));
        }
        if old != (state.zone.poi, state.view().interaction()) {
            writer.write(ClientEvent::HudDirty);
        }
    }
    for fx in state.combat.tactics.pending_bursts.drain(..) {
        writer.write(ClientEvent::VfxSpawn(VfxCue::Impact(fx)));
    }
}

fn dispatch(mut reader: MessageReader<ClientEvent>, mut state: StateMut) {
    for event in reader.read() {
        match *event {
            ClientEvent::ZoneChanged { from, to } => {
                debug_assert_ne!(from, to);
                state.camera.frame_spawn(to, state.net.authoritative);
                state.zone.view = crate::zone_view::view(to);
                state.zone.splashes = Default::default();
                state.zone.prints = Default::default();
                state.zone.biome = crate::zone_view::biome(to, state.hero.local.pos);
                state.ui.dirty = true;
            }
            ClientEvent::HudDirty => state.ui.dirty = true,
            ClientEvent::AudioCue(AudioCue::Step(surface)) => state.ui.sounds.step = Some(surface),
            ClientEvent::AudioCue(AudioCue::SpellCast) => state.ui.sounds.cast = true,
            ClientEvent::AudioCue(AudioCue::World(cue)) => state.ui.cue = Some(cue),
            ClientEvent::VfxSpawn(VfxCue::Impact(fx)) => {
                // One impact sound per frame even for simultaneous cross strikes.
                state.ui.sounds.impact |= fx.kind != tactics::Impact::Departure;
                state.combat.tactics.bursts.push(fx);
            }
            ClientEvent::VfxSpawn(VfxCue::Running(track)) => {
                let last = state.zone.prints.len() - 1;
                state.zone.prints.copy_within(..last, 1);
                state.zone.prints[0] = track;
            }
            ClientEvent::VfxSpawn(VfxCue::Splash(pos)) => {
                let last = state.zone.splashes.len() - 1;
                state.zone.splashes.copy_within(..last, 1);
                state.zone.splashes[0] = (pos, 0.62);
            }
        }
    }
}

fn rotate(mut events: ResMut<Messages<ClientEvent>>) {
    events.update();
}

impl ClientWorld {
    fn run_client(&mut self) {
        self.schedule.run(&mut self.world);
    }
    pub fn predict(&mut self, seq: u64, intent: Intent) {
        self.world.resource_mut::<InputQueue>().intent = Some((seq, intent));
        self.run_client();
    }
    pub fn receive(&mut self, reply: Reply, now: u64) {
        self.world.resource_mut::<Prediction>().reply = Some((reply, now));
        self.run_client();
    }
    pub fn dismiss_result(&mut self) {
        self.world.resource_mut::<InputQueue>().dismiss = true;
        self.run_client();
    }
    pub fn frame(&mut self, seconds: f64) -> bool {
        self.world.resource_mut::<Prediction>().seconds = Some(seconds);
        self.run_client();
        self.world.resource::<Prediction>().step
    }
    #[cfg(test)]
    pub(super) fn player(&self) -> &FreePlayer {
        &self.world.resource::<Prediction>().player
    }
}

#[cfg(test)]
mod tests;
