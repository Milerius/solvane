//! Snapshot targets and locomotion are owned by actors, never by the render cache.
use super::{
    ActiveZoneState, CharId, ClassId, LocalHeroState, NetworkSyncState, PI, Peer, Pose, StateMut,
    TAU, Vec3, WorldPos, gesture, position, radians, schedule::Prediction, sim,
};
use bevy_ecs::prelude::*;

#[derive(Component, PartialEq)]
pub(super) struct RemotePeer {
    pub(super) char_id: CharId,
    name: String,
    class: ClassId,
    appearance: [u8; 12],
    equipment: [u8; 4],
    ride: kernel::mount::Ride,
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
    aboard: bool,
    wave: Option<(u64, f32)>,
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
    world.insert_resource(ActorInbox::default());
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
        self.yaw = if delta.abs() <= 0.00001 {
            radians(self.heading)
        } else {
            self.yaw + delta * (1. - (-9. * dt).exp())
        };
    }
}

impl RemotePeer {
    fn new(peer: Peer) -> Self {
        Self {
            char_id: peer.char_id,
            class: peer.class,
            name: peer.name,
            appearance: peer.appearance,
            equipment: peer.equipment,
            ride: peer.ride,
        }
    }

    fn sync(
        mut remote: Mut<Self>,
        peer: Peer,
        mut pose: Mut<InterpolatedPose>,
        mut gait: Mut<GaitState>,
        reset: bool,
        steps: u16,
    ) {
        let goal = position(peer.pos);
        let snap =
            reset || pose.aboard != peer.aboard_skiff || goal.distance_squared(pose.pos) > 9.;
        if snap {
            pose.pos = goal;
            pose.yaw = radians(peer.yaw_mrad);
            *gait = GaitState::default();
        }
        let delta = goal - pose.goal;
        // A 100 ms tick covers 0.26 m walking or 0.44 m running.
        let run =
            !snap && delta.x * delta.x + delta.z * delta.z > (0.35 * f32::from(steps)).powi(2);
        if gait.run != run || gait.walking != peer.moving {
            gait.run = run;
            gait.walking = peer.moving;
        }
        if snap || pose.from != pose.pos || pose.goal != goal || pose.heading != peer.yaw_mrad {
            pose.from = pose.pos;
            pose.goal = goal;
            pose.heading = peer.yaw_mrad;
            pose.aboard = peer.aboard_skiff;
        }
        remote.set_if_neq(Self::new(peer));
    }

    fn advance(
        &self,
        pose: &mut InterpolatedPose,
        gait: &mut GaitState,
        zone: &ActiveZoneState,
        seat: &mut usize,
        fraction: f32,
        dt: f32,
    ) {
        if let Some((_, age)) = &mut pose.wave {
            *age += dt;
        }
        if pose.aboard {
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
        gait.animate(
            dt,
            travel,
            &mut pose.yaw,
            pose.heading,
            self.appearance[1] == 1,
        );
    }
}

type ActorKind = Or<(With<RemotePeer>, With<ResidentNpc>)>;
type Actors<'a> = (
    Entity,
    &'a mut InterpolatedPose,
    &'a mut GaitState,
    Option<&'a mut RemotePeer>,
    Option<&'a ResidentNpc>,
    Option<&'a mut LookAtTarget>,
);

pub(super) fn sync_network_entities(
    world: &mut World,
    actors: &mut QueryState<Actors, ActorKind>,
    mut departed: Local<Vec<Entity>>,
) {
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
    for (entity, mut pose, mut gait, remote, npc, look) in actors.iter_mut(world) {
        if let Some(remote) = remote {
            if let Some(i) = newcomers.iter().position(|p| p.char_id == remote.char_id) {
                RemotePeer::sync(remote, newcomers.swap_remove(i), pose, gait, snap, steps);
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
            if snap || walk || gait.walking || pose.goal != position(goal) || pose.heading != yaw {
                pose.target(&mut gait, goal, ahead, yaw, walk, snap);
            }
        }
    }
    for entity in departed.drain(..) {
        world.despawn(entity);
    }
    for peer in newcomers {
        let goal = position(peer.pos);
        world.spawn((
            InterpolatedPose {
                pos: goal,
                from: goal,
                goal,
                aboard: peer.aboard_skiff,
                heading: peer.yaw_mrad,
                yaw: radians(peer.yaw_mrad),
                ..Default::default()
            },
            GaitState {
                walking: peer.moving,
                ..Default::default()
            },
            RemotePeer::new(peer),
        ));
    }
}

impl InterpolatedPose {
    fn active(&self, gait: &GaitState) -> bool {
        self.aboard
            || self.wave.is_some()
            || self.pos != self.goal
            || gait.walking
            || gait.stride > 0.00001
            || gait.turn.abs() > 0.00001
            || (self.yaw - radians(self.heading)).abs() > 0.00001
    }
}

fn step_look_at(
    look: &mut Mut<LookAtTarget>,
    pose: &InterpolatedPose,
    stride: f32,
    player: Vec3,
    ease: f32,
) {
    let d = player - pose.pos;
    let offset = if d.length_squared() >= 16. {
        0.
    } else {
        let turn = (d.x.atan2(d.z) - pose.yaw + PI).rem_euclid(TAU) - PI;
        turn.clamp(-1.3, 1.3) * (1. - stride) * ((4. - d.length()) * 0.5).clamp(0., 1.)
    };
    let change = offset - look.yaw_offset;
    if change.abs() > 0.00001 {
        look.yaw_offset += change * ease;
    } else if change != 0. {
        look.yaw_offset = offset;
    }
}

fn extract_peer(
    out: &mut Vec<Pose>,
    i: usize,
    peer: &Mut<RemotePeer>,
    pose: &Mut<InterpolatedPose>,
    gait: &Mut<GaitState>,
) {
    let added = i == out.len();
    if added {
        out.push(Pose::idle(peer.char_id, peer.class));
    }
    let slot = &mut out[i];
    // Despawning a peer can swap an unchanged peer into this slot. A
    // Changed-only query would skip that row and leave the wrong outfit.
    if added || peer.is_changed() || slot.id != peer.char_id {
        slot.id = peer.char_id;
        slot.class = peer.class;
        slot.name.clone_from(&peer.name);
        slot.appearance = peer.appearance;
        slot.equipment = peer.equipment;
        slot.ride = peer.ride;
    } else if !pose.is_changed() && !gait.is_changed() {
        return;
    }
    slot.pos = pose.pos;
    slot.yaw = pose.yaw;
    slot.phase = gait.phase;
    slot.stride = gait.stride;
    slot.speed = gait.speed;
    slot.turn = gait.turn;
    slot.wave = pose.wave;
    slot.aboard = pose.aboard;
}

// Each actor can be extracted immediately after interpolation. Only the
// skiff seats depend on iteration order. A receive without a display tick
// must still publish arrivals, equipment changes and departures.
pub(super) fn present_actors(
    clock: Res<Prediction>,
    mut state: StateMut,
    actors: Query<Actors, ActorKind>,
) {
    let elapsed = clock.into_inner().elapsed;
    let received = state.inbox.players.take().is_some();
    if !received && elapsed.is_none() {
        return;
    }
    let tick = state.net.tick;
    let player = &state.hero.local;
    let mut seat = usize::from(player.aboard);
    let island = crate::zone_view::island(state.zone.space);
    let mut fraction = 0.;
    let mut ease = 0.;
    if let Some(dt) = elapsed {
        state.net.tick_age += dt;
        fraction = (state.net.tick_age * 10.).min(1.);
        state.zone.skiff.advance(fraction, dt);
        if island {
            ease = 1. - (-6. * dt).exp();
        }
    }
    let cache = &mut *state.peers;
    let mut count = 0;
    for (_, mut pose, mut gait, remote, npc, look) in actors {
        if let Some(peer) = remote {
            if let Some(dt) = elapsed
                && pose.active(&gait)
            {
                peer.advance(&mut pose, &mut gait, &state.zone, &mut seat, fraction, dt);
            }
            if received {
                let wave = gesture(peer.char_id, pose.wave, &cache.emotes, tick);
                if pose.wave != wave {
                    pose.wave = wave;
                }
            }
            extract_peer(&mut cache.remotes, count, &peer, &pose, &gait);
            count += 1;
        } else if let (Some(npc), Some(mut look)) = (npc, look) {
            if let Some(dt) = elapsed
                && (island || npc.kind == NpcKind::Guide)
            {
                if pose.active(&gait) {
                    pose.advance(&mut gait, dt);
                }
                if npc.kind == NpcKind::Resident {
                    step_look_at(&mut look, &pose, gait.stride, player.pos, ease);
                }
            }
            if !pose.is_changed() && !gait.is_changed() && !look.is_changed() {
                continue;
            }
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
