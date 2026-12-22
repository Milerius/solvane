//! Snapshot presentation. Only an accepted action creates a new batch of effects.
mod choreography;
mod life;
use super::{State, StateMut, ground, position, radians};
use crate::{camera::millimeters, zone_view::arena_space};
use bevy_math::Vec3;
pub use choreography::RELEASE;
use choreography::{AnimStep, VisualUnit};
use kernel::{CellCoord as Cell, Team, WorldPos};
pub use life::Life;
use proto::{BattleSnapshot, CombatLogEvent as Event, MobSnapshot, WorldClientIntent as Intent};
use sim_core::{BattlePreview, ClassSpell, HitPreview, TileMark};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Every natural attack announces itself. Only the Archon's pulse is a room
/// mechanism that resolves between turns, so its body still needs a wind-up.
fn pulse_caster(prev: &BattleSnapshot, b: &BattleSnapshot) -> Option<u8> {
    b.units
        .iter()
        .find(|u| u.hp > 0 && u.kind == Some(sim_core::MobKind::BellArchon))
        .filter(|_| prev.pulse > 0 && prev.turn != b.turn)
        .map(|u| u.id)
}

/// The fixed middle tile of the current board.
pub fn arena_center(b: &BattleSnapshot) -> Vec3 {
    tile(b, Cell::new(6, 6))
}

pub fn tile(b: &BattleSnapshot, cell: Cell) -> Vec3 {
    if b.board_id.0 != 0 {
        return position(b.origin) + Vec3::new(f32::from(cell.x), 0., f32::from(cell.y));
    }
    ground(
        arena_space(b),
        (
            b.origin.x_mm + i32::from(cell.x) * 1000,
            b.origin.z_mm + i32::from(cell.y) * 1000,
        ),
    )
}

pub use kernel::dungeon::bell_pad;

pub fn facing(direction: proto::Facing) -> f32 {
    f32::from(direction.axis()) * FRAC_PI_2
}

#[derive(Clone, Copy, Default)]
pub struct PatrolPose {
    pub pos: Vec3,
    pub yaw: f32,
    pub trot: f32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Impact {
    Hit,
    Flank,
    Backstab,
    Shield,
    Heal,
    Blink,
    Push,
    Defeated,
    Departure,
    Area,
    Burn,
    Poison,
    Rooted,
    Tackled,
}

#[derive(Clone, Copy)]
pub struct Burst {
    pub pos: Vec3,
    pub age: f32,
    pub direction: Vec3,
    pub kind: Impact,
    pub element: u8,
    pub amount: u32,
    pub unit: u8,
}

#[derive(Default, PartialEq, Eq)]
enum ArenaStyle {
    #[default]
    Terrain,
    Tactical,
}

#[derive(Default)]
pub struct Tactics {
    pub patrols: [PatrolPose; sim_core::dawnbreak_map::MONSTER_PATROL_ANCHORS.len() + 2],
    style: ArenaStyle,
    pub patrol_hover: Option<u8>,
    pub voices: Vec<(u8, u8)>,
    pub threats: [[sim_core::Threat; 13]; 13],
    // Team damage dealt, taken, enemies defeated, recovery and absorbed guard.
    pub summary: [u32; 5],
    pub selected_spell: Option<u8>,
    pub targets: Option<BattlePreview>,
    pub hover: Option<Cell>,
    pub hits: Vec<HitPreview>,
    pub footprint: [u16; 13],
    pub(super) pending_bursts: Vec<Burst>,
    pub bursts: Vec<Burst>,
    pub pending: Option<u64>,
    pub revision: u32,
    pub level_up: bool,
    pub fanfare: bool,
    pub enemy_playback: bool,
    /// Fighter card under the pointer. It wins over the board ray.
    pub card: Option<u8>,
    /// Browser time of the latest battle frame, in milliseconds.
    pub announced: u64,
    /// Largest lens impulse of the current frame.
    pub kick: f32,
    pub visual: [VisualUnit; 8],
    steps: Vec<AnimStep>,
    elapsed: f32,
    performer: Option<u8>,
    pub cast_target: Option<(Cell, u8)>,
}

impl Tactics {
    /// During automatic turns the server has already handed off to the next hero.
    pub fn displayed_actor(&self, active: u8) -> u8 {
        match self.steps.first() {
            Some(AnimStep::Walk { unit, .. }) => *unit,
            Some(AnimStep::Cast { caster, .. }) => *caster,
            // Impacts and slides belong to the action that caused them.
            Some(_) => self.performer.unwrap_or(active),
            None => active,
        }
    }

    /// Ticks left in a shared turn. The room's clock also runs through the
    /// playback of an enemy round. Zero means no deadline.
    pub fn turn_left(&self, b: &BattleSnapshot, now: u64) -> u16 {
        if b.turn_ticks == 0 {
            return 0;
        }
        let spent = u16::try_from(now.saturating_sub(self.announced) / 100).unwrap_or(u16::MAX);
        b.turn_ticks.saturating_sub(spent).max(1)
    }

    pub fn tactical(&self) -> bool {
        self.style == ArenaStyle::Tactical
    }

    pub fn toggle_style(&mut self) {
        self.style = if self.tactical() {
            ArenaStyle::Terrain
        } else {
            ArenaStyle::Tactical
        };
        self.changed();
    }

    fn summarize(&mut self, prev: &BattleSnapshot, b: &BattleSnapshot) {
        if prev.units.len() != b.units.len() {
            return;
        }
        for (old, new) in prev.units.iter().zip(&b.units) {
            let enemy = old.kind.is_some();
            let absorbed = old.shield.saturating_sub(new.shield);
            let damage = old.hp.saturating_sub(new.hp) + absorbed;
            self.summary[usize::from(!enemy)] += damage;
            if enemy {
                self.summary[2] += u32::from(old.hp > 0 && new.hp == 0);
            } else {
                self.summary[3] += new.hp.saturating_sub(old.hp);
                self.summary[4] += absorbed;
            }
        }
    }

    pub fn changed(&mut self) {
        self.revision = self.revision.wrapping_add(1);
    }

    pub fn resolve(&mut self) {
        self.pending = None;
        self.changed();
    }

    pub fn advance(
        &mut self,
        mobs: &[MobSnapshot],
        battle: Option<&BattleSnapshot>,
        local: kernel::CharId,
        dt: f32,
    ) -> (bool, bool) {
        let k = 1. - (-16. * dt).exp();
        for (pose, m) in self.patrols.iter_mut().zip(mobs) {
            let goal = position(m.pos);
            let yaw = radians(m.yaw_mrad);
            if pose.pos == Vec3::ZERO || pose.pos.distance_squared(goal) > 2. {
                *pose = PatrolPose {
                    pos: goal,
                    yaw,
                    trot: 0.,
                };
            } else {
                let moving = f32::from(pose.pos.distance_squared(goal) > 0.0001);
                pose.trot += (moving - pose.trot) * k;
                pose.pos = pose.pos.lerp(goal, k);
                pose.yaw += ((yaw - pose.yaw + PI).rem_euclid(TAU) - PI) * k;
            }
        }
        self.bursts.retain_mut(|fx| {
            fx.age += dt;
            fx.age < 1.1
        });
        battle.map_or((false, false), |b| self.animate(b, local, dt))
    }

    pub fn flash(&self, id: u8) -> f32 {
        self.bursts
            .iter()
            .filter(|fx| {
                fx.unit == id
                    && fx.age >= 0.
                    && matches!(
                        fx.kind,
                        Impact::Hit
                            | Impact::Flank
                            | Impact::Backstab
                            | Impact::Burn
                            | Impact::Poison
                    )
            })
            .map(|fx| 1. - fx.age * 4.)
            .fold(0., f32::max)
    }

    pub fn mark(&self, p: Cell) -> TileMark {
        self.targets
            .as_ref()
            .map_or(TileMark::None, |map| map.mark(p))
    }

    pub fn predecessor(&self, p: Cell) -> Option<Cell> {
        self.targets.as_ref()?.predecessor(p)
    }

    pub fn intent(&self, p: Cell) -> Option<Intent> {
        self.predecessor(p)?;
        let gx = i8::try_from(p.x).ok()?;
        let gz = i8::try_from(p.y).ok()?;
        Some(match self.selected_spell {
            Some(spell_slot) => Intent::CombatCast { spell_slot, gx, gz },
            None => Intent::CombatMove { gx, gz },
        })
    }
}

impl State<'_> {
    pub fn challengeable(&self, m: &MobSnapshot) -> bool {
        self.net.online
            && self.combat.battle.is_none()
            && self.combat.room.is_none()
            && self.hero.preview.is_none()
            && !self.hero.local.aboard
            && self.net.pending_travel.is_none()
            && self.combat.tactics.pending.is_none()
            && m.alive
            && (!m.in_combat || m.joinable)
            && crate::zone_view::encounter(self.zone.space, m.id)
    }

    pub fn in_reach(&self, m: MobSnapshot) -> bool {
        let p = self.hero.local.pos;
        // The patrol and peer snapshots share a tick. Prediction may cross
        // the radius before the room has accepted the approach.
        m.in_reach(self.net.authoritative)
            && m.in_reach(WorldPos {
                x_mm: millimeters(p.x),
                y_mm: millimeters(p.y),
                z_mm: millimeters(p.z),
            })
    }

    pub fn challenge(&self) -> Option<u8> {
        self.combat
            .mobs
            .iter()
            .filter(|m| self.challengeable(m) && self.in_reach(**m))
            .min_by(|a, b| {
                let d = |m: &MobSnapshot| position(m.pos).distance_squared(self.hero.local.pos);
                d(a).total_cmp(&d(b))
            })
            .map(|m| m.id)
    }

    pub fn can_place(&self, cell: Cell) -> bool {
        self.combat.battle.as_ref().is_some_and(|b| {
            b.phase == proto::BattlePhase::Placement
                && b.ready_mask & (1 << self.ally_slot(self.hero.local.id)) == 0
                && b.placement_slots.contains(&cell)
                // The room swaps the hero with an unowned companion.
                && b.units
                    .iter()
                    .all(|u| u.pos != cell || (u.team == Team::Ally && u.owner.is_none()))
        })
    }

    pub fn tile_intent(&self, cell: Cell) -> Option<Intent> {
        let b = self.combat.battle.as_ref()?;
        if (!b.hero_turn && b.phase != proto::BattlePhase::Placement)
            || self.combat.tactics.pending.is_some()
            || self.combat.tactics.enemy_playback
        {
            return None;
        }
        if let (Some(p), Some(spell_slot)) = (b.active_pillar, self.combat.tactics.selected_spell)
            && (cell == p || cell == bell_pad(p))
            && self.spell()?.damage > 0
        {
            return Some(Intent::CombatCast {
                spell_slot,
                gx: p.x.try_into().ok()?,
                gz: p.y.try_into().ok()?,
            });
        }
        if self.can_place(cell) {
            return Some(Intent::CombatPlace {
                gx: cell.x.try_into().ok()?,
                gz: cell.y.try_into().ok()?,
            });
        }
        self.combat.tactics.intent(cell)
    }

    pub fn spell(&self) -> Option<ClassSpell> {
        let b = self.combat.battle.as_ref()?;
        b.units
            .get(usize::from(b.active_unit))?
            .equipped_spell(self.combat.tactics.selected_spell?)
    }
}
mod forecast;
impl StateMut<'_> {
    // Cache the shared prediction for both the ground marker and the HUD.
    pub fn hover_cell(&mut self, cell: Option<Cell>) {
        if self.combat.tactics.hover == cell {
            return;
        }
        self.combat.tactics.hover = cell;
        self.combat.tactics.hits.clear();
        self.combat.tactics.footprint = [0; 13];
        self.combat.tactics.threats = [[sim_core::Threat::None; 13]; 13];
        if let (Some(b), Some(p)) = (&self.combat.battle, cell)
            && self.combat.tactics.selected_spell.is_none()
            && let Some(u) = b
                .units
                .iter()
                .find(|u| u.pos == p && u.kind.is_some() && u.hp > 0)
        {
            self.combat.tactics.threats = sim_core::threat_rows(b, u.id);
        }
        if let (Some(b), Some(sp), Some(p)) = (&self.combat.battle, self.view().spell(), cell)
            && self.combat.tactics.mark(p) == TileMark::SpellValidTarget
        {
            let footprint = forecast::footprint(b, sp, p);
            if sp.damage > 0 {
                self.combat.tactics.hits = sim_core::preview_hit(b, sp, p);
            }
            self.combat.tactics.footprint = footprint;
        }
    }

    pub fn cancel_selection(&mut self) -> bool {
        let armed = self.combat.tactics.selected_spell.is_some();
        if armed {
            self.select_spell(None);
        }
        armed
    }

    pub fn select_spell(&mut self, slot: Option<u8>) {
        let Some(b) = self
            .combat
            .battle
            .as_ref()
            .filter(|b| b.hero_turn && b.phase == proto::BattlePhase::Active)
        else {
            return;
        };
        if let Some(slot) = slot {
            let Some(u) = b.units.get(usize::from(b.active_unit)) else {
                return;
            };
            let Some(spell) = u.equipped_spell(slot) else {
                return;
            };
            let i = usize::from(slot);
            if u.ap < spell.ap_cost
                || u.lp < spell.lp_cost
                || sim_core::spell_rule(spell.id).is_some_and(|r| {
                    u.mp < r[1] || u.book.cooldown[i] > 0 || u.book.casts[i] >= r[11]
                })
            {
                return;
            }
        }
        let selected = if slot == self.combat.tactics.selected_spell {
            None
        } else {
            slot
        };
        let targets = Some(BattlePreview::for_view(
            b,
            selected.and_then(|id| b.units.get(usize::from(b.active_unit))?.equipped_spell(id)),
        ));
        self.combat.tactics.selected_spell = selected;
        self.combat.tactics.targets = targets;
        self.hover_cell(None);
        self.combat.tactics.changed();
    }

    pub(super) fn present_battle(&mut self, battle: Option<BattleSnapshot>) {
        let combat = &mut *self.combat;
        let t = &mut combat.tactics;
        t.resolve();
        t.level_up = false;
        t.targets = None;
        t.hover = None;
        t.hits.clear();
        t.footprint = [0; 13];
        t.threats = [[sim_core::Threat::None; 13]; 13];
        t.patrol_hover = None;
        t.selected_spell = None;
        // A fast follow-up can overtake a projectile. Land pending effects once
        // at the previous receipt, without deferring the next accepted action.
        if battle.is_some() {
            t.pending_bursts
                .extend(t.steps.drain(..).filter_map(|step| match step {
                    AnimStep::Impact(fx) => Some(fx),
                    _ => None,
                }));
        } else {
            t.steps.clear();
        }
        t.elapsed = 0.;
        t.performer = None;
        t.enemy_playback = false;
        if let (Some(prev), Some(b)) = (&combat.battle, &battle) {
            let room_changed = prev.dungeon_room != b.dungeon_room
                || prev.crypt_hazards().map(|h| h.0) != b.crypt_hazards().map(|h| h.0);
            if room_changed {
                // A room opens in the killing action's snapshot. Its fresh
                // roster replaces the defeated actors, including their IDs.
                for enemy in prev.units.iter().filter(|u| u.kind.is_some() && u.hp > 0) {
                    if let Some(kind) = enemy.kind {
                        t.voices.push((kind as u8, 2));
                    }
                    t.summary[0] += enemy.hp + enemy.shield;
                    t.summary[2] += 1;
                }
                t.pending_bursts.clear();
                t.bursts.clear();
                t.visual = [VisualUnit::default(); 8];
            } else {
                if b.units.len() > prev.units.len() {
                    self.ui.toast = Some(("combat_coop_joined".into(), 2.4));
                }
                t.summarize(prev, b);
                t.reset_poses(prev);
                t.events(prev, b);
            }
            if t.steps.is_empty() {
                t.reset_poses(b);
            }
        } else {
            t.summary = [0; 5];
            t.bursts.clear();
            t.card = None;
            t.visual = [VisualUnit::default(); 8];
            if let Some(b) = &battle {
                t.reset_poses(b);
            }
            t.fanfare = false;
            self.camera
                .battle(battle.as_ref().map(crate::camera::battle_yaw));
            self.motion.correction = Vec3::ZERO;
        }
        if let Some(reward) = battle.as_ref().and_then(|b| b.outcome) {
            t.level_up = reward.progression.level > self.hero.progression.level;
            t.fanfare = !t.result_pending();
            self.hero.progression = reward.progression;
        }
        t.cast_target = None;
        self.combat.battle = battle;
        self.sync_partner();
        self.select_spell(None);
    }
}
