//! Snapshot targets and locomotion are owned by actors, never by the render cache.
use super::{
    ActiveZoneState, CharId, ClassId, LocalHeroState, NetworkSyncState, PI, Peer, Pose, StateMut,
    TAU, Vec3, WorldPos, gesture, position, radians, schedule::Prediction, sim,
};
use bevy_ecs::prelude::*;

#[derive(Component)]
pub(super) struct RemotePeer {
    pub(super) char_id: CharId,
    name: String,
    class: ClassId,
    appearance: [u8; 12],
    equipment: [u8; 4],
    aboard: bool,
    wave: Option<(u64, f32)>,
}

#[derive(Component, Clone, Copy)]
pub(super) struct ResidentNpc {
    pub(super) id: u8,
    pub(super) kind: NpcKind,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum NpcKind {
    Resident,
    Guide,
}

#[derive(Component, Default, Clone, Copy)]
pub(super) struct InterpolatedPose {
    pub(super) pos: Vec3,
    pub(super) from: Vec3,
    pub(super) goal: Vec3,
    ahead: Vec3,
    heading: i16,
    yaw: f32,
    age: f32,
}

#[derive(Component, Default, Clone, Copy)]
pub(super) struct GaitState {
    pub(super) phase: f32,
    pub(super) stride: f32,
    pub(super) turn: f32,
    pub(super) speed: f32,
    pub(super) walking: bool,
    pub(super) run: bool,
}

#[derive(Component, Default)]
pub(super) struct LookAtTarget {
    pub(super) yaw_offset: f32,
}

#[derive(Clone, Copy, Default)]
pub(super) struct NpcFrame {
    pub(super) pos: Vec3,
    pub(super) yaw: f32,
    pub(super) walking: bool,
    pub(super) phase: f32,
    pub(super) weight: f32,
    pub(super) look: f32,
}

#[derive(Resource, Default)]
pub(super) struct ActorInbox {
    players: Option<Vec<Peer>>,
    steps: u16,
    snap: bool,
    patrol: bool,
}
impl ActorInbox {
    pub(super) fn queue(&mut self, players: Vec<Peer>, steps: u16, snap: bool, patrol: bool) {
        self.players = Some(players);
        self.steps = steps;
        self.snap = snap;
        self.patrol = patrol;
    }
    pub(super) fn clear(&mut self) {
        self.queue(Vec::new(), 1, true, false);
    }
}

pub(super) fn populate(world: &mut World) {
    world.init_resource::<ActorInbox>();
    for (kind, count) in [
        (NpcKind::Guide, sim::NPC_COUNT),
        (NpcKind::Resident, sim::dawnbreak_map::NPCS.len()),
    ] {
        for id in (0_u8..).take(count) {
            world.spawn((
                ResidentNpc { id, kind },
                InterpolatedPose::default(),
                GaitState::default(),
                LookAtTarget::default(),
            ));
        }
    }
}

impl InterpolatedPose {
    pub(super) fn target(
        &mut self,
        gait: &mut GaitState,
        p: WorldPos,
        ahead: WorldPos,
        yaw: i16,
        walking: bool,
        snap: bool,
    ) {
        let goal = position(p);
        self.heading = yaw;
        if snap || self.pos.distance_squared(goal) > 9. {
            self.pos = goal;
            self.from = goal;
            self.goal = goal;
            self.yaw = radians(yaw);
            self.age = 0.;
            gait.phase = 0.;
            gait.stride = f32::from(walking);
        } else if goal != self.goal {
            // A late packet confirms the segment already being displayed.
            // Retain its progress so the remainder plays at the same speed.
            if gait.walking && self.age > 0.1 && goal == self.ahead {
                self.from = self.goal;
                self.age = (self.age - 0.1).min(0.1);
            } else {
                self.from = self.pos;
                self.age = 0.;
            }
            self.goal = goal;
        } else if walking && !gait.walking {
            // Mainland patrols announce departure while still at the stop.
            self.from = self.pos;
            self.age = 0.;
        }
        gait.walking = walking;
        self.ahead = if walking { position(ahead) } else { goal };
    }

    pub(super) fn advance(&mut self, gait: &mut GaitState, dt: f32) {
        // Only a new destination starts a window. An unchanged waypoint or
        // repeated snapshot must not rewind the last segment.
        let previous = self.age;
        self.age = (previous + dt).min(0.25);
        // Patrols are deterministic. Bridge a late snapshot along the actual
        // next leg, including its endpoint, without coasting through a turn.
        let fraction = self.age * 10.;
        let next = if fraction <= 1. {
            self.from.lerp(self.goal, fraction)
        } else {
            self.goal.lerp(self.ahead, (fraction - 1.).min(1.))
        };
        let distance = (next - self.pos).with_y(0.).length();
        let moving = gait.walking || distance > 0.0005;
        let rate = if moving { 15. } else { 10. };
        gait.stride += (f32::from(moving) - gait.stride) * (1. - (-rate * dt).exp());

        // Charge only the portion with no known motion. Limit catch-up to
        // walking cadence and stop predicting 150 ms past the last goal.
        let horizon = if self.ahead == self.goal { 0.1 } else { 0.2 };
        let gap = if !gait.walking {
            0.
        } else if distance == 0. {
            self.age - previous
        } else {
            (self.age - previous.max(horizon)).max(0.)
        };
        let stride = distance.min(1.6 * (dt - gap).max(0.)) + 0.95 * gap;
        gait.phase = (gait.phase + stride * PI / 0.55) % TAU;
        self.pos = next;
        let delta = (radians(self.heading) - self.yaw + PI).rem_euclid(TAU) - PI;
        self.yaw += delta * (1. - (-9. * dt).exp());
    }
}

impl RemotePeer {
    fn new(peer: &Peer) -> Self {
        Self {
            char_id: peer.char_id,
            class: peer.class,
            name: peer.name.clone(),
            appearance: peer.appearance,
            equipment: peer.equipment,
            aboard: peer.aboard_skiff,
            wave: None,
        }
    }

    fn sync(
        &mut self,
        peer: &Peer,
        pose: &mut InterpolatedPose,
        gait: &mut GaitState,
        reset: bool,
        steps: u16,
    ) {
        let goal = position(peer.pos);
        let snap =
            reset || self.aboard != peer.aboard_skiff || goal.distance_squared(pose.pos) > 9.;
        if snap {
            pose.pos = goal;
            pose.yaw = radians(peer.yaw_mrad);
            *gait = GaitState::default();
        }
        let delta = goal - pose.goal;
        // A 100 ms tick covers 0.26 m walking or 0.44 m running.
        gait.run =
            !snap && delta.x * delta.x + delta.z * delta.z > (0.35 * f32::from(steps)).powi(2);
        gait.walking = peer.moving;
        pose.from = pose.pos;
        pose.goal = goal;
        pose.heading = peer.yaw_mrad;
        self.aboard = peer.aboard_skiff;
        self.class = peer.class;
        self.appearance = peer.appearance;
        self.equipment = peer.equipment;
        self.name.clone_from(&peer.name);
    }

    fn advance(
        &mut self,
        pose: &mut InterpolatedPose,
        gait: &mut GaitState,
        zone: &ActiveZoneState,
        seat: &mut usize,
        fraction: f32,
        dt: f32,
    ) {
        if let Some((_, age)) = &mut self.wave {
            *age += dt;
        }
        if self.aboard {
            pose.pos = zone.skiff.passenger(*seat);
            *seat += 1;
            pose.yaw = zone.skiff.yaw;
            *gait = GaitState::default();
            return;
        }
        let next = pose.from.lerp(pose.goal, fraction);
        let travel = if gait.walking || gait.stride > 0. {
            (next - pose.pos).with_y(0.).length()
        } else {
            0.
        };
        pose.pos = next;
        let delta = (radians(pose.heading) - pose.yaw + PI).rem_euclid(TAU) - PI;
        pose.yaw += delta * (1. - (-18. * dt).exp());
        gait.animate(dt, travel, delta, self.appearance[1] == 1);
    }
}

type Actors<'a> = (
    Entity,
    &'a mut InterpolatedPose,
    &'a mut GaitState,
    Option<&'a mut RemotePeer>,
    Option<&'a ResidentNpc>,
    Option<&'a mut LookAtTarget>,
);

pub(super) fn sync_network_entities(world: &mut World, actors: &mut QueryState<Actors>) {
    let mut inbox = world.resource_mut::<ActorInbox>();
    let (snap, steps, patrol) = (inbox.snap, inbox.steps, inbox.patrol);
    let Some(players) = inbox.players.as_mut() else {
        return;
    };
    let mut newcomers = std::mem::take(players);
    let space = world.resource::<ActiveZoneState>().space;
    let local = world.resource::<LocalHeroState>().local.id;
    let tick = world.resource::<NetworkSyncState>().tick;
    newcomers.retain(|p| p.char_id != local && p.space == space);
    let mut departed = Vec::new();
    for (entity, mut pose, mut gait, remote, npc, look) in actors.iter_mut(world) {
        if let Some(mut remote) = remote {
            if let Some(i) = newcomers.iter().position(|p| p.char_id == remote.char_id) {
                remote.sync(&newcomers.swap_remove(i), &mut pose, &mut gait, snap, steps);
            } else {
                departed.push(entity);
            }
        } else if let (Some(npc), Some(mut look)) = (npc, look)
            && patrol
        {
            if snap {
                look.yaw_offset = 0.;
            }
            let next = tick.saturating_add(1);
            let (goal, ahead, yaw, walk) = match npc.kind {
                NpcKind::Guide => {
                    let (p, yaw, walk) = sim::npc_pose(npc.id, tick);
                    (p, sim::npc_pose(npc.id, next).0, yaw, walk)
                }
                NpcKind::Resident => {
                    let at = |t| sim::npc_routine_poses(space, t).nth(usize::from(npc.id));
                    let (Some(p), Some(q)) = (at(tick), at(next)) else {
                        continue;
                    };
                    (p.pos, q.pos, p.yaw_mrad, p.walking)
                }
            };
            pose.target(&mut gait, goal, ahead, yaw, walk, snap);
        }
    }
    for entity in departed {
        world.despawn(entity);
    }
    for peer in newcomers {
        let goal = position(peer.pos);
        world.spawn((
            RemotePeer::new(&peer),
            InterpolatedPose {
                pos: goal,
                from: goal,
                goal,
                heading: peer.yaw_mrad,
                yaw: radians(peer.yaw_mrad),
                ..Default::default()
            },
            GaitState {
                walking: peer.moving,
                ..Default::default()
            },
        ));
    }
}

pub(super) fn interpolate_actors(
    clock: Res<Prediction>,
    hero: Res<LocalHeroState>,
    mut net: ResMut<NetworkSyncState>,
    mut zone: ResMut<ActiveZoneState>,
    mut actors: Query<Actors>,
) {
    let Some(dt) = clock.into_inner().elapsed else {
        return;
    };
    net.tick_age += dt;
    let fraction = (net.tick_age * 10.).min(1.);
    zone.skiff.advance(fraction, dt);
    let mut seat = usize::from(hero.into_inner().local.aboard);
    for (_, mut pose, mut gait, peer, npc, _) in &mut actors {
        if let Some(mut peer) = peer {
            peer.advance(&mut pose, &mut gait, &zone, &mut seat, fraction, dt);
        } else if npc
            .is_some_and(|n| n.kind == NpcKind::Guide || crate::zone_view::island(zone.space))
        {
            pose.advance(&mut gait, dt);
        }
    }
}

pub(super) fn step_look_at(
    clock: Res<Prediction>,
    hero: Res<LocalHeroState>,
    zone: Res<ActiveZoneState>,
    mut actors: Query<Actors>,
) {
    let Some(dt) = clock.into_inner().elapsed else {
        return;
    };
    if !crate::zone_view::island(zone.into_inner().space) {
        return;
    }
    let player = hero.into_inner().local.pos;
    for (_, pose, gait, _, npc, look) in &mut actors {
        if let (Some(npc), Some(mut look)) = (npc, look)
            && npc.kind == NpcKind::Resident
        {
            let d = player - pose.pos;
            let turn = (d.x.atan2(d.z) - pose.yaw + PI).rem_euclid(TAU) - PI;
            let offset = turn.clamp(-1.3, 1.3)
                * (1. - gait.stride)
                * ((4. - d.length()) * 0.5).clamp(0., 1.);
            look.yaw_offset += (offset - look.yaw_offset) * (1. - (-6. * dt).exp());
        }
    }
}

pub(super) fn extract_render_instances(
    clock: Res<Prediction>,
    mut state: StateMut,
    actors: Query<Actors>,
) {
    let received = state.inbox.players.take().is_some();
    if !received && clock.into_inner().elapsed.is_none() {
        return;
    }
    let tick = state.net.tick;
    let cache = &mut *state.peers;
    let mut count = 0;
    for (_, pose, gait, remote, npc, look) in actors {
        if let Some(mut p) = remote {
            if received {
                p.wave = gesture(p.char_id, p.wave, &cache.emotes, tick);
            }
            // Retain name buffers between frames. The extracted poses have no targets or clocks.
            let mut name = cache
                .remotes
                .get_mut(count)
                .map_or_else(String::new, |p| std::mem::take(&mut p.name));
            name.clone_from(&p.name);
            let draw = Pose {
                id: p.char_id,
                appearance: p.appearance,
                equipment: p.equipment,
                name,
                class: p.class,
                pos: pose.pos,
                yaw: pose.yaw,
                phase: gait.phase,
                stride: gait.stride,
                speed: gait.speed,
                turn: gait.turn,
                wave: p.wave,
                aboard: p.aboard,
            };
            if let Some(slot) = cache.remotes.get_mut(count) {
                *slot = draw;
            } else {
                cache.remotes.push(draw);
            }
            count += 1;
        } else if let (Some(npc), Some(look)) = (npc, look) {
            let frames = match npc.kind {
                NpcKind::Resident => &mut cache.residents,
                NpcKind::Guide => &mut cache.guides,
            };
            frames[usize::from(npc.id)] = NpcFrame {
                pos: pose.pos,
                yaw: pose.yaw,
                walking: gait.walking,
                phase: gait.phase,
                weight: gait.stride,
                look: look.yaw_offset,
            };
        }
    }
    cache.remotes.truncate(count);
    if received {
        state.sync_partner();
    }
}
