use super::{
    Camera, ClassId, Cue, FreePlayer, Intent, Locale, Peer, Poi, Pose, RegionId, ResMut, Resource,
    Skiff, SpaceId, Studio, SurfaceKind, Tactics, Vec3, World, WorldPos,
    actors::{ActorInbox, NpcFrame},
    focus, position, schedule, sim,
};
#[derive(Resource)]
pub struct LocalHeroState {
    pub local: Pose,
    pub satchel: [u16; 3],
    pub progression: proto::ProgressionSnapshot,
    pub preview: Option<[u8; 12]>,
    pub preview_monster: Option<u8>,
    pub wardrobe: Option<[u8; 4]>,
    pub preview_equipment: Option<[u8; 4]>,
    pub(super) studio: Studio,
}

#[derive(Clone, Copy, Default)]
pub struct Footprint {
    pub pos: Vec3,
    pub dust: bool,
    pub remaining: f32,
}

#[derive(Resource)]
pub struct ActiveZoneState {
    pub space: SpaceId,
    pub view: crate::zone_view::ZoneView,
    pub wildlife: Vec<[f32; 4]>,
    pub prints: [Footprint; 4],
    pub splashes: [(Vec3, f32); 8],
    pub region: RegionId,
    pub mask: u8,
    pub skiff: Skiff,
    pub biome: [f32; 4],
    pub climate: [f32; 4],
    pub harvest_ready_mask: u64,
    pub poi: Option<Poi>,
    pub surface: SurfaceKind,
}

impl ActiveZoneState {
    fn new(p: &Peer) -> Self {
        Self {
            space: p.space,
            view: crate::zone_view::view(p.space),
            wildlife: Vec::with_capacity(72),
            prints: Default::default(),
            splashes: [(Vec3::ZERO, 0.); 8],
            region: p.region,
            mask: p.attuned_mask,
            skiff: Skiff::new((&sim::SkiffState::default()).into()),
            biome: [1., 0., 0., 0.],
            climate: [470., 0., 0., 0.],
            harvest_ready_mask: 0,
            poi: None,
            surface: p.surface,
        }
    }
}

#[derive(Resource)]
pub struct NetworkSyncState {
    pub workshop: Option<(u64, u8)>,
    pub(super) tick: u64,
    pub(super) tick_age: f32,
    pub(super) last_motion: u64,
    pub(super) last_switch: u64,
    pub pending_travel: Option<u64>,
    pub(super) audio: Option<Cue>,
    pub online: bool,
    pub status: String,
    pub rtt: u64,
    pub server_tick_us: u16,
    pub total_online: u16,
    pub downlink_bps: u32,
    pub(super) authoritative: WorldPos,
}

/// Extracted display data for rendering and picking. All motion lives on entities.
#[derive(Resource)]
pub struct RenderInstances {
    pub(super) remotes: Vec<Pose>,
    pub(super) residents: Vec<NpcFrame>,
    pub(super) guides: Vec<NpcFrame>,
    pub emotes: Vec<sim::ActiveEmote>,
    pub(crate) partners: Vec<Pose>,
}

#[derive(Resource)]
pub struct TacticalClientState {
    pub room: Option<sim::RoomView>,
    pub loot: String,
    pub seal: f32,
    pub mobs: Vec<proto::MobSnapshot>,
    pub tactics: Tactics,
    pub battle: Option<proto::BattleSnapshot>,
    pub audience: Option<proto::PublicRound>,
    pub watching: Option<u8>,
    pub subscription: Option<u64>,
}

#[derive(Resource)]
pub struct MovementState {
    pub(super) correction: Vec3,
    pub steer: (i8, i8),
    pub(super) goal: Option<(u16, u16)>,
    pub path: Vec<Vec3>,
    pub hover: Option<Vec3>,
    pub run: bool,
    pub(super) remainder: f32,
    pub(super) distance: f32,
}

#[derive(Default)]
pub struct FrameSounds {
    pub step: Option<SurfaceKind>,
    pub cast: bool,
    pub impact: u32,
}

#[derive(Resource)]
pub struct HudState {
    pub story: Option<u64>,
    pub workshop: Option<u8>,
    pub locale: Locale,
    pub muted: bool,
    pub volume: f32,
    pub reduced_motion: bool,
    pub sounds: FrameSounds,
    pub toast: Option<(String, f32)>,
    pub dirty: bool,
    pub cue: Option<Cue>,
    pub fps: u32,
    pub(super) frame_count: u16,
    pub(super) elapsed: f64,
}

// Borrow only. No cloned poses, snapshots or secondary sources of truth.
pub struct State<'w> {
    pub hero: &'w LocalHeroState,
    pub zone: &'w ActiveZoneState,
    pub net: &'w NetworkSyncState,
    pub peers: &'w RenderInstances,
    pub combat: &'w TacticalClientState,
    pub motion: &'w MovementState,
    pub ui: &'w HudState,
    pub camera: &'w Camera,
}

#[derive(bevy_ecs::system::SystemParam)]
pub struct StateMut<'w> {
    pub(super) inbox: ResMut<'w, ActorInbox>,
    pub hero: ResMut<'w, LocalHeroState>,
    pub zone: ResMut<'w, ActiveZoneState>,
    pub net: ResMut<'w, NetworkSyncState>,
    pub peers: ResMut<'w, RenderInstances>,
    pub combat: ResMut<'w, TacticalClientState>,
    pub motion: ResMut<'w, MovementState>,
    pub ui: ResMut<'w, HudState>,
    pub camera: ResMut<'w, Camera>,
}

impl StateMut<'_> {
    pub fn view(&self) -> State<'_> {
        State {
            hero: &self.hero,
            zone: &self.zone,
            net: &self.net,
            peers: &self.peers,
            combat: &self.combat,
            motion: &self.motion,
            ui: &self.ui,
            camera: &self.camera,
        }
    }
}

pub struct ClientWorld {
    pub(super) world: World,
    pub(super) schedule: bevy_ecs::schedule::Schedule,
    pub(super) access: bevy_ecs::system::SystemState<StateMut<'static>>,
}

impl ClientWorld {
    pub fn state(&self) -> State<'_> {
        State {
            hero: self.world.resource(),
            zone: self.world.resource(),
            net: self.world.resource(),
            peers: self.world.resource(),
            combat: self.world.resource(),
            motion: self.world.resource(),
            ui: self.world.resource(),
            camera: self.world.resource(),
        }
    }

    pub fn state_mut(&mut self) -> StateMut<'_> {
        let Ok(state) = self.access.get_mut(&mut self.world) else {
            unreachable!("Client resources are installed once and never removed")
        };
        state
    }

    pub fn backdrop() -> Result<Self, &'static str> {
        let look = kernel::dye_catalog::default_appearance(ClassId::AEGISWARDEN);
        let mut world = Self::new("Solvane".into(), look.to_bytes())?;
        // Start facing the cascade, with the plaza to the left of the title.
        let view = position(sim_core::WATERFALL_POS) - position(sim_core::SPAWN_POS);
        world.state_mut().camera.yaw = (-view.z).atan2(view.x);
        world.state_mut().camera.backdrop_orbit(0.);
        Ok(world)
    }

    /// Only tab preferences carry over between characters and the title screen.
    pub fn replace(&mut self, mut next: Self) {
        let old = self.state();
        let mut new = next.state_mut();
        new.ui.locale = old.ui.locale;
        new.ui.muted = old.ui.muted;
        new.ui.volume = old.ui.volume;
        new.ui.reduced_motion = old.ui.reduced_motion;
        let view = &old.combat.tactics.view;
        new.combat.tactics.view.tactical = view.tactical;
        new.combat.tactics.view.occlusion = view.occlusion;
        *self = next;
    }

    pub fn new(name: String, appearance: [u8; 12]) -> Result<Self, &'static str> {
        let equipment = kernel::dye_catalog::default_equipment(ClassId(appearance[0]));
        Self::with_equipment(name, appearance, equipment.to_bytes())
    }

    pub fn with_equipment(
        name: String,
        appearance: [u8; 12],
        equipment: [u8; 4],
    ) -> Result<Self, &'static str> {
        let player = FreePlayer::predicted(name, appearance, equipment)?;
        let p = Peer::from(&player);

        let mut world = World::new();
        world.insert_resource(LocalHeroState {
            local: Pose::new(&p),
            satchel: [0; 3],
            progression: proto::ProgressionSnapshot::default(),
            preview: None,
            wardrobe: None,
            preview_equipment: None,
            preview_monster: None,
            studio: Studio::Off,
        });
        world.insert_resource(ActiveZoneState::new(&p));
        world.insert_resource(NetworkSyncState {
            workshop: None,
            tick: 0,
            tick_age: 0.,
            last_motion: 0,
            last_switch: 0,
            pending_travel: None,
            audio: None,
            online: false,
            status: "connecting".into(),
            rtt: 0,
            server_tick_us: 0,
            total_online: 0,
            downlink_bps: 0,
            authoritative: p.pos,
        });
        world.insert_resource(RenderInstances {
            remotes: vec![],
            residents: vec![NpcFrame::default(); sim::dawnbreak_map::NPCS.len()],
            guides: vec![NpcFrame::default(); sim::NPC_COUNT],
            emotes: vec![],
            partners: Vec::new(),
        });
        world.insert_resource(TacticalClientState {
            room: None,
            loot: String::new(),
            seal: 0.,
            mobs: vec![],
            tactics: Tactics::default(),
            battle: None,
            audience: None,
            watching: None,
            subscription: None,
        });
        world.insert_resource(MovementState {
            correction: Vec3::ZERO,
            steer: (0, 0),
            goal: None,
            path: vec![],
            hover: None,
            run: true,
            remainder: 0.,
            distance: 0.,
        });
        world.insert_resource(HudState {
            story: None,
            workshop: None,
            locale: Locale::En,
            muted: false,
            volume: 0.5,
            reduced_motion: false,
            sounds: FrameSounds::default(),
            toast: None,
            dirty: true,
            cue: None,
            fps: 0,
            frame_count: 0,
            elapsed: 0.,
        });

        world.insert_resource(Camera::new(focus(position(p.pos))));
        schedule::install_client(&mut world, player);
        let access = bevy_ecs::system::SystemState::new(&mut world);
        Ok(Self {
            world,
            schedule: schedule::build_client_schedule(),
            access,
        })
    }
    pub fn disconnect(&mut self) {
        self.world.resource_mut::<ActorInbox>().clear();
        self.predict(0, Intent::Steer { dir_x: 0, dir_z: 0 });
        let mut s = self.state_mut();
        s.ui.story = None;
        s.net.online = false;
        s.net.server_tick_us = 0;
        s.net.total_online = 0;
        s.net.downlink_bps = 0;
        s.net.rtt = 0;
        s.peers.emotes.clear();
        s.combat.room = None;
        s.combat.loot.clear();
        s.combat.mobs.clear();
        s.combat.watching = None;
        s.combat.subscription = None;
        s.combat.audience = None;
        s.hero.preview_monster = None;
        s.hero.preview = None;
        s.hero.preview_equipment = None;
        s.camera.unfit();
        s.ui.dirty = true;
        s.present_battle(None);
        s.net.last_motion = 0;
        s.zone.harvest_ready_mask = 0;
        s.net.last_switch = 0;
        s.net.pending_travel = None;
        if s.net.status == "connecting" {
            "offline".clone_into(&mut s.net.status);
        }
    }
}
