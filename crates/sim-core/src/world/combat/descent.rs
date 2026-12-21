//! Admission and state shared by the two dungeons.
use super::{
    ActiveBattle, BELFRY_DUNGEON, BattleAction, BattlePhase, BattleStatus, CharId, CombatRoom,
    EffectOp, HeroStats, SILENT_CRYPT, Team, admission,
};
use bevy_ecs::world::World;
use kernel::{SpaceId, WorldPos};

/// The hatch shares the position of the Valdoria arch but has a distinct intent.
pub fn at_belfry(pos: WorldPos) -> bool {
    crate::zone_registry::within_reach(pos, crate::WAYSTONES[0].1)
}

/// Recheck each enrolled avatar at the last Ready.
pub fn at_gate(hero: &crate::WorldPeerState, mob: u8) -> bool {
    !hero.aboard_skiff
        && match mob {
            SILENT_CRYPT => {
                hero.space == crate::zone_registry::starting_zone(true).space
                    && super::sanctuary::at_crypt(hero.pos)
            }
            BELFRY_DUNGEON => hero.space == SpaceId::Exterior && at_belfry(hero.pos),
            _ => false,
        }
}

/// Stage a private placement. Payment is deferred until the last Ready.
pub fn descend(
    world: &mut World,
    id: CharId,
    mob: u8,
    tier: u8,
    host: Option<CharId>,
    stats: HeroStats,
) -> Result<(), &'static str> {
    let next = stage_descent(world, id, mob, tier, host, stats)?;
    admission::commit_placement(world, id, next)
}

/// Prepare an unpaid dungeon placement. The final ready still freezes the party.
pub fn stage_descent(
    world: &mut World,
    id: CharId,
    mob: u8,
    tier: u8,
    host: Option<CharId>,
    stats: HeroStats,
) -> Result<ActiveBattle, &'static str> {
    if tier > 3 || world.resource::<CombatRoom>().battle(id).is_some() {
        return Err("combat_unavailable");
    }
    let hero = crate::player_state(world, id).ok_or("world_join_first")?;
    if !at_gate(&hero, mob) {
        return Err("combat_too_far");
    }
    let mut battle = match mob {
        SILENT_CRYPT if host.is_none() => ActiveBattle::sanctuary(&hero, mob, stats.level, 0)?,
        SILENT_CRYPT | BELFRY_DUNGEON => {
            if let Some(other) = host {
                let mut b = world
                    .resource::<CombatRoom>()
                    .battle(other)
                    .filter(|b| {
                        b.mob_id == mob
                            && b.dungeon.tier == tier
                            && b.dungeon.managed
                            && b.dungeon.run == 0
                    })
                    .ok_or("combat_unavailable")?
                    .clone();
                b.join(&hero, stats.level)?;
                b
            } else {
                ActiveBattle::ring(&hero, stats.level)?
            }
        }
        _ => return Err("combat_too_far"),
    };
    battle.mob_id = mob;
    battle.dungeon.tier = tier;
    battle.dungeon.managed = true;
    let saved = battle
        .units
        .iter()
        .take(battle.anchors.len())
        .map(|u| u.pos)
        .collect::<Vec<_>>();
    let budget = battle.placement_ms;
    if mob == BELFRY_DUNGEON {
        battle.belfry_room(1);
    } else {
        battle.open_room(1);
    }
    if host.is_some() {
        for (u, p) in battle.units.iter_mut().zip(saved) {
            u.pos = p;
        }
        battle.placement_ms = budget;
        battle.face_teams();
    }
    admission::stage_seat(world, id, battle, stats, host.is_some())
}

/// Rebind a persisted checkpoint to a new process-local lease before spawning.
pub fn restore_descent(world: &mut World, mut battle: ActiveBattle) -> Result<(), &'static str> {
    battle.validate_checkpoint()?;
    let mut room = world.resource_mut::<CombatRoom>();
    if battle.dungeon.run == 0
        || battle.status() != BattleStatus::Active
        || battle.participants().any(|id| room.battle(id).is_some())
    {
        return Err("combat_unavailable");
    }
    room.reserve(&mut battle)?;
    let seats = battle.participants().collect::<Vec<_>>();
    room.commit(battle);
    for id in seats {
        room.disconnect(id);
    }
    super::sync_encounters(world);
    Ok(())
}

/// Enemy health and power as a percentage of the story value.
pub fn enemy_percent(tier: u8) -> u32 {
    match tier {
        1 => 120,
        2 => 145,
        3 => 175,
        _ => 100,
    }
}

impl ActiveBattle {
    /// Choose the Resonance objective bonus before any keys are consumed.
    pub fn select_track(&mut self, loot: bool) -> Result<(), &'static str> {
        if self.dungeon.tier == 0
            || self.dungeon.run != 0
            || self.phase() != BattlePhase::Placement
            || self.placement_ms == 0
        {
            return Err("combat_unavailable");
        }
        if self.loot_track != loot {
            self.loot_track = loot;
            self.pack.revision = self.pack.revision.wrapping_add(1);
            self.reset_consent();
        }
        Ok(())
    }

    /// Requires a writer checkpoint on every action after admission.
    pub fn managed_run(&self) -> bool {
        self.dungeon.managed
    }

    fn scaled(&self, base: u32) -> u32 {
        let pct = u64::from(enemy_percent(self.dungeon.tier));
        u32::try_from(u64::from(base) * pct / 100).unwrap_or(u32::MAX)
    }

    pub(super) fn hostile_power(&self, base: u16) -> u16 {
        u16::try_from(self.scaled(u32::from(base) * (100 + 8 * self.additional_seats()) / 100))
            .unwrap_or(u16::MAX)
    }

    fn additional_seats(&self) -> u32 {
        u32::try_from(self.anchors.len().saturating_sub(1)).unwrap_or_default()
    }
    pub(super) fn scale_enemies(&mut self) {
        for i in self.anchors.len()..self.units.len() {
            let hp = self.scaled(self.units[i].max_hp * (100 + 45 * self.additional_seats()) / 100);
            self.units[i].max_hp = hp;
            self.units[i].hp = hp;
        }
    }

    pub(super) fn drink(&mut self, i: usize, code: u8) -> Result<(), &'static str> {
        let (_, _, heal) = kernel::dungeon::TONICS
            .into_iter()
            .find(|t| t.0 == code)
            .ok_or("invalid_item")?;
        let hero = self.units[i];
        if self.dungeon.tier == 0
            || self.dungeon.drank & (1 << i) != 0
            || hero.team != Team::Ally
            || hero.hp == 0
            || hero.hp == hero.max_hp
        {
            return Err("combat_unavailable");
        }
        if hero.ap < 2 {
            return Err("no_points");
        }
        self.units[i].ap -= 2;
        self.dungeon.drank |= 1 << i;
        self.effect(i, i, EffectOp::Heal(heal), None, hero.pos);
        Ok(())
    }

    /// Freeze a fresh sheet at first Ready. Rebuild the base unit so lobby
    /// bonuses never stack with a later equip.
    pub fn freeze_hero(
        &mut self,
        hero: &crate::WorldPeerState,
        stats: HeroStats,
    ) -> Result<(), &'static str> {
        if self.dungeon.run != 0 || !self.dungeon.managed {
            return Err("combat_unavailable");
        }
        let i = self.hero_index(hero.char_id).ok_or("combat_unavailable")?;
        let old = self.units[i];
        let mut unit = super::BattleUnitSnapshot::hero(old.id, hero, old.pos, stats.level);
        unit.apply_stats(stats);
        unit.actor_id = old.actor_id;
        unit.facing = old.facing;
        self.units[i] = unit;
        Ok(())
    }

    /// The zone assigns the durable ID only on the first paid or story activation.
    pub fn checkpoint(&mut self, run: u64) -> Result<(), &'static str> {
        if run == 0 || (self.dungeon.run != 0 && run != self.dungeon.run) {
            return Err("combat_unavailable");
        }
        self.dungeon.run = run;
        self.dungeon.attempt = self.dungeon.attempt.max(1);
        self.dungeon.revision = self
            .dungeon
            .revision
            .checked_add(1)
            .ok_or("combat_unavailable")?;
        Ok(())
    }

    /// Wipes return to the same chamber without clearing the run or its tonic bits.
    pub fn retry_wipe(&mut self) {
        if self.status() != BattleStatus::Defeat || self.dungeon.run == 0 {
            return;
        }
        let attempt = self.dungeon.attempt.max(1).saturating_add(1);
        if self.mob_id == BELFRY_DUNGEON {
            self.belfry_room(self.dungeon.room);
        } else if self.mob_id == SILENT_CRYPT {
            self.open_room(self.dungeon.room);
        }
        self.dungeon.attempt = attempt;
    }

    /// All enrolled seats must have readied before the writer may debit the keys.
    pub fn entering(&self, action: BattleAction) -> bool {
        self.dungeon.run == 0
            && self.phase() == BattlePhase::Active
            && action == BattleAction::CombatReady
    }
}
