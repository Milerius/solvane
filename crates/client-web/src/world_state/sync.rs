use super::{
    ClassId, Cue, FreePlayer, Intent, Map, Peer, Pose, Reply, Skiff, StateMut, focus, ground,
    position, radians,
};
fn combat_intent(input: &Intent) -> bool {
    matches!(
        input,
        Intent::ChallengeMob(_)
            | Intent::Tactics(_)
            | Intent::CombatUnready
            | Intent::PlaceHero(_)
            | Intent::JoinBattle(_)
            | Intent::Descend { .. }
            | Intent::JoinDungeon(_)
            | Intent::OpenBossChest { .. }
            | Intent::EngagePack { .. }
            | Intent::UseTonic(_)
            | Intent::CombatPlace { .. }
            | Intent::CombatReady
            | Intent::CombatCast { .. }
            | Intent::CombatMove { .. }
            | Intent::FaceDirection(_)
            | Intent::CombatEndTurn
            | Intent::CombatRetreat
    )
}

impl StateMut<'_> {
    pub(super) fn predict(&mut self, player: &mut FreePlayer, seq: u64, input: &Intent) {
        if let Intent::Tactics(proto::TacticalIntent::Watch(target)) = input {
            self.combat.watching = target.map(|(mob, _)| mob);
            self.combat.subscription = Some(seq);
            self.combat.audience = None;
            return;
        }
        if self.combat.room.is_some() && self.room_motion(input) {
            return;
        }
        if combat_intent(input) {
            self.combat.tactics.cast_target = match *input {
                Intent::CombatCast { gx, gz, spell_slot } => {
                    Some((kernel::CellCoord::new(gx.into(), gz.into()), spell_slot))
                }
                _ => None,
            };
            self.combat.tactics.pending = Some(seq);
            self.combat.tactics.changed();
            return;
        }
        if self
            .combat
            .battle
            .as_ref()
            .is_some_and(|b| b.phase != proto::BattlePhase::Finished)
        {
            return;
        }
        let space = self.zone.space;
        match *input {
            Intent::StoryStep(_) => self.ui.story = Some(seq),
            Intent::UseWorkshop(id) => self.net.workshop = Some((seq, id)),
            Intent::MoveTo { x_mm, z_mm } => {
                self.net.last_motion = seq;
                self.motion.steer = (0, 0);
                let route = player.destination(x_mm, z_mm).unwrap_or_default();
                self.motion.goal = route
                    .last()
                    .and_then(|&(x, z)| Map::world_to_cell(space, x, z));
                self.motion.path = route
                    .into_iter()
                    .map(|point| ground(space, point))
                    .collect();
            }
            Intent::Steer { dir_x, dir_z } => {
                self.net.last_motion = seq;
                self.motion.steer = (dir_x, dir_z);
                self.motion.goal = None;
                self.motion.path.clear();
                player.steer(dir_x, dir_z);
            }
            Intent::SetRunMode(run) => {
                self.motion.run = run;
                player.set_run_mode(run);
            }
            Intent::WarpWaystone(_)
            | Intent::ToggleShrineDoor
            | Intent::ToggleSkiff
            | Intent::TravelDawnbreak { .. } => {
                self.net.pending_travel = Some(seq);
            }
            Intent::SetAppearance {
                appearance,
                equipment,
                ref name,
            } => {
                self.net.last_switch = seq;
                self.hero.local.class = ClassId(appearance[0]);
                self.hero.local.appearance = appearance;
                self.hero.local.equipment = equipment;
                self.hero.local.name.clone_from(name);
            }
            Intent::SwitchClass(class) => {
                self.net.last_switch = seq;
                player.switch_class(class);
                self.hero.local.class = player.class;
                self.hero.local.appearance[0] = player.class.0;
                self.hero.local.equipment = player.equipment;
            }
            _ => {}
        }
    }

    pub(super) fn sync_partner(&mut self) {
        let peers = &mut *self.peers;
        let mut count = 0;
        if let Some(b) = &self.combat.battle {
            for u in &b.units {
                let Some(class) = u.class else { continue };
                if u.team != kernel::Team::Ally || u.owner == Some(self.hero.local.id) {
                    continue;
                }
                // The server companion has no socket or participant ID.
                let id = u.owner.unwrap_or(kernel::CharId(0));
                if let Some(remote) = peers.remotes.iter().find(|r| r.id == id) {
                    if count == peers.partners.len() {
                        peers.partners.push(remote.clone());
                    } else {
                        peers.partners[count].clone_from(remote);
                    }
                } else if peers
                    .partners
                    .get(count)
                    .is_none_or(|p| p.id != id || p.class != class)
                {
                    let mut pose = self.hero.local.clone();
                    pose.id = id;
                    pose.class = class;
                    pose.appearance = kernel::dye_catalog::default_appearance(class).to_bytes();
                    pose.equipment = kernel::dye_catalog::default_equipment(class).to_bytes();
                    pose.name.clear();
                    peers.partners.truncate(count);
                    peers.partners.push(pose);
                }
                count += 1;
            }
        }
        peers.partners.truncate(count);
    }

    pub(super) fn update_battle(
        &mut self,
        player: &mut FreePlayer,
        battle: Option<proto::BattleSnapshot>,
    ) {
        self.combat.room = None;
        if battle.is_some() {
            self.combat.watching = None;
            self.combat.audience = None;
            self.motion.steer = (0, 0);
            self.motion.goal = None;
            self.motion.path.clear();
            self.net.last_motion = 0;
            player.steer(0, 0);
            player.moving = false;
        } else if self.combat.battle.is_some() {
            self.hero.local.rest();
            self.hero.local.pos = position(player.pos);
            self.hero.local.yaw = radians(player.yaw_mrad);
        }
        self.present_battle(battle);
    }

    fn sync_receipts(&mut self, reply: &Reply) -> bool {
        if let Some(seq) = self.ui.story
            && (matches!(reply, Reply::Snapshot { last_seq, .. } if *last_seq >= seq)
                || matches!(reply, Reply::Rejected { seq: id, .. } if *id == seq))
        {
            self.ui.story = None;
        }
        if let Some((seq, station)) = self.net.workshop {
            match reply {
                Reply::Rejected { seq: id, reason } if *id == seq => {
                    self.net.workshop = None;
                    // Reach was verified before checking the optional lesson sample.
                    if reason == "item_not_owned" {
                        self.ui.workshop = Some(station);
                        return true;
                    }
                }
                Reply::Snapshot { last_seq, .. } if *last_seq >= seq => {
                    self.net.workshop = None;
                    self.ui.workshop = Some(station);
                }
                _ => {}
            }
        }
        false
    }

    pub(super) fn receive(&mut self, player: &mut FreePlayer, reply: Reply, now: u64) {
        if self.sync_receipts(&reply) {
            return;
        }
        match reply {
            Reply::Dungeon(room) => self.visit(player, room),
            Reply::BossLoot {
                first,
                items,
                xp,
                sunmarks,
            } => self.boss_loot(first, items, xp, sunmarks),
            Reply::WatchUpdate(round) => {
                // A subscription opens with an empty acknowledgement. A later
                // empty update closes it when the host leaves or disables viewing.
                if self.combat.subscription.take().is_none() && round.is_none() {
                    self.combat.watching = None;
                }
                self.combat.audience = round;
            }
            Reply::BattleUpdate(battle) => self.update_battle(player, battle),
            Reply::Welcome {
                total_online,
                progression,
                battle,
                mobs,
                char_id,
                players,
                skiff,
                satchel,
                harvest_ready_mask,
                emotes,
                tick,
                ..
            } => {
                let Some(p) = players.iter().find(|p| p.char_id == char_id) else {
                    return;
                };
                self.ui.story = None;
                player.char_id = char_id;
                self.net.total_online = total_online;
                self.net.server_tick_us = 0;
                self.hero.local = Pose::new(p);
                self.zone.skiff = Skiff::new(skiff);
                self.zone.mask = p.attuned_mask;
                self.hero.satchel = satchel;
                self.zone.harvest_ready_mask = harvest_ready_mask;
                self.peers.emotes = emotes;
                self.combat.mobs = mobs;
                self.hero.progression = progression;
                self.update_battle(player, battle);
                self.net.online = true;
                self.sync(player, players, 0, tick, true);
            }
            Reply::Snapshot {
                server_tick_us,
                total_online,
                mobs,
                last_seq,
                players,
                skiff,
                satchel,
                harvest_ready_mask,
                emotes,
                tick,
            } => {
                self.net.server_tick_us = server_tick_us;
                self.net.total_online = total_online;
                if self.hero.satchel != satchel {
                    self.net.audio = Some(Cue::Harvest);
                } else if emotes
                    .iter()
                    .any(|e| e.char_id == self.hero.local.id && !self.peers.emotes.contains(e))
                {
                    self.net.audio = Some(Cue::Emote);
                }
                self.hero.satchel = satchel;
                self.zone.harvest_ready_mask = harvest_ready_mask;
                self.peers.emotes = emotes;
                self.combat.mobs = mobs;
                self.zone.skiff.update(skiff);
                self.sync(player, players, last_seq, tick, false);
            }
            Reply::Pong { client_ms } => self.net.rtt = now.saturating_sub(client_ms),
            Reply::Rejected { seq, reason } => self.reject(seq, reason),
        }
    }

    fn reject(&mut self, seq: u64, reason: String) {
        if self.combat.subscription == Some(seq) {
            self.combat.subscription = None;
            self.combat.watching = None;
        }
        if self.combat.tactics.pending == Some(seq) {
            self.combat.tactics.resolve();
            self.combat.tactics.cast_target = None;
        }
        if self.net.pending_travel == Some(seq) {
            self.net.pending_travel = None;
        }
        if self.net.online {
            self.net.audio = Some(Cue::Deny);
            self.ui.toast = Some((reason, 2.4));
        } else {
            self.net.status = reason;
        }
    }

    fn sync(
        &mut self,
        player: &mut FreePlayer,
        players: Vec<Peer>,
        ack: u64,
        tick: u64,
        welcome: bool,
    ) {
        let previous_space = self.zone.space;
        if let Some(p) = players.iter().find(|p| p.char_id == self.hero.local.id) {
            self.reconcile(player, p, ack);
        }
        let snap = welcome || self.zone.space != previous_space;
        let patrol = !players.is_empty() && (snap || tick > self.net.tick);
        let steps = u16::try_from(tick.saturating_sub(self.net.tick))
            .unwrap_or(u16::MAX)
            .max(1);
        self.net.tick = tick;
        self.net.tick_age = 0.;
        self.inbox.queue(players, steps, snap, patrol);
        self.hero.local.gesture(&self.peers.emotes, tick);
    }

    fn reconcile(&mut self, p: &mut FreePlayer, peer: &Peer, ack: u64) {
        self.net.authoritative = peer.pos;
        if ack >= self.net.last_switch {
            self.hero.local.class = peer.class;
            self.hero.local.appearance = peer.appearance;
            self.hero.local.equipment = peer.equipment;
            self.hero.local.name.clone_from(&peer.name);
            p.appearance = peer.appearance;
            p.equipment = peer.equipment;
            p.name.clone_from(&peer.name);
            p.class = peer.class;
        }
        if peer.attuned_mask & !self.zone.mask != 0 {
            self.ui.toast = Some(("waystone_attuned".into(), 2.6));
            self.net.audio = Some(Cue::Waystone);
        }
        self.zone.mask = peer.attuned_mask;
        self.zone.region = peer.region;
        // RoomView is ordered and owns the private pose. A periodic snapshot
        // from the previous landing must never rewind a crossing.
        if self.combat.room.is_some() {
            p.space = self.zone.space;
            p.pos = peer.pos;
            return;
        }
        let space = peer.space;
        let travel = self.net.pending_travel.is_some_and(|seq| ack >= seq);
        let snap =
            space != self.zone.space || travel || peer.aboard_skiff != self.hero.local.aboard;
        if snap {
            self.net.audio = Some(if space != self.zone.space {
                Cue::Door
            } else if peer.aboard_skiff != self.hero.local.aboard {
                Cue::Bell
            } else {
                Cue::Waystone
            });
            if space != self.zone.space {
                self.motion.hover = None;
                self.zone.poi = None;
            }
            self.net.pending_travel = None;
            self.zone.space = space;
            // A travel acknowledgement may predate the latest fitting save.
            // Only the sequence check above may reconcile the character's look.
            self.hero.local.pos = position(peer.pos);
            self.hero.local.yaw = radians(peer.yaw_mrad);
            self.hero.local.aboard = peer.aboard_skiff;
            self.hero.local.rest();
            self.camera.target = focus(self.hero.local.pos);
            self.motion.goal = None;
            self.motion.path.clear();
            self.motion.steer = (0, 0);
            p.waypoints.clear();
            p.steer_x = 0;
            p.steer_z = 0;
        }
        p.space = space;
        p.aboard_skiff = peer.aboard_skiff;
        self.hero.local.ride = peer.ride;
        p.set_ride(peer.ride);
        p.attuned_mask = self.zone.mask;
        p.region = peer.region;
        if ack < self.net.last_motion && !snap {
            return;
        }
        // Correct simulation immediately. Move discontinuities to a decaying visual offset.
        if self.combat.battle.is_none() {
            self.motion.correction = self.hero.local.pos - position(peer.pos);
        }
        p.pos = peer.pos;
        p.yaw_mrad = peer.yaw_mrad;
        p.surface = peer.surface;
        p.moving = peer.moving;
        if let Some(goal) = self.motion.goal {
            if !peer.moving {
                p.waypoints.clear();
                self.motion.goal = None;
            } else if let Some(from) = Map::world_to_cell(space, p.pos.x_mm, p.pos.z_mm) {
                p.waypoints = Map::find_path(space, from, goal);
                if from == goal {
                    p.waypoints.push(goal);
                }
            }
            self.motion.path = p
                .waypoints
                .iter()
                .map(|&(x, z)| ground(space, Map::cell_center_mm(space, x, z)))
                .collect();
        }
    }
}
