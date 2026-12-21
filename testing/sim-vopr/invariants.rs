use crate::{Check, IDS};
use kernel::{CharId, MatchId};
use proto::{BattleSnapshot, WorldServerEnvelope, decode_world_server, encode_world_server};
use sim_core::{ActiveBattle, BattlePhase, CombatLogEvent as Event, StatusKind};
use sim_math::{apply_damage, transfer_kamas};
use std::collections::BTreeSet;

// A finite test treasury pays the real patrol reward once per (battle, participant).
// This is an in-memory receipt oracle. The SQLite replays cover durable settlement.
#[derive(Debug, PartialEq, Eq)]
pub struct Ledger {
    funds: [u64; 3],
    receipts: BTreeSet<(MatchId, CharId)>,
}

impl Ledger {
    pub fn new() -> Self {
        Self {
            funds: [100, 100, 1000],
            receipts: BTreeSet::new(),
        }
    }

    pub fn pay(&mut self, from: usize, to: usize, amount: u64) {
        let before = self.funds;
        let result = transfer_kamas(before[from], before[to], amount);
        if let Some((debit, credit)) = result {
            self.funds[from] = debit;
            self.funds[to] = credit;
            assert_eq!(before[from] - debit, amount);
            assert_eq!(credit - before[to], amount);
        } else {
            assert!(amount > before[from]);
            assert_eq!(before, self.funds);
        }
    }

    pub fn settle(&mut self, battle: &ActiveBattle, amount: u64) {
        for id in battle.participants() {
            if self.receipts.insert((battle.battle_id(), id)) {
                let peer = usize::from(id == IDS[1]);
                assert_eq!(id, IDS[peer]);
                self.pay(2, peer, amount);
            }
        }
        assert_eq!(self.receipts.len(), battle.participants().count());
        assert_eq!(1000 - self.funds[2], amount * self.receipts.len() as u64);
    }

    pub fn check(&self) {
        assert_eq!(
            self.funds.iter().map(|&v| u128::from(v)).sum::<u128>(),
            1200
        );
    }
}

pub fn bounds(battle: &ActiveBattle) {
    for unit in battle.units() {
        assert!(unit.max_hp > 0 && unit.hp <= unit.max_hp);
        assert!(unit.lp <= unit.max_lp);
        if unit.owner.is_some() {
            assert!(unit.ap <= 6 && unit.mp <= 3);
        }
    }
}

pub fn damage(before: &ActiveBattle, after: &ActiveBattle) -> u32 {
    bounds(after);
    // Enemy scaling occurs when placement closes. Only compare stable rosters.
    if before.phase() != BattlePhase::Active {
        return 0;
    }
    let mut expected = before.units().to_vec();
    let mut hits = 0;
    for &event in after.events() {
        match event {
            Event::StatusTick { status, .. } if status == StatusKind::Rooted as u8 => {}
            Event::Damaged { unit, amount, .. } | Event::StatusTick { unit, amount, .. } => {
                let u = &mut expected[usize::from(unit)];
                assert!(amount <= u.hp + u.shield);
                let hit = apply_damage(u.hp, u.shield, amount);
                assert_eq!(hit.hp_lost + (u.shield - hit.shield_after), amount);
                (u.hp, u.shield) = (hit.hp_after, hit.shield_after);
                hits += u32::from(amount > 0);
            }
            Event::Healed { unit, amount } => expected[usize::from(unit)].hp += amount,
            Event::Shielded { unit, amount } => expected[usize::from(unit)].shield += amount,
            Event::Defeated(i) => assert_eq!(expected[usize::from(i)].hp, 0),
            _ => {}
        }
    }
    assert_eq!(expected.len(), after.units().len());
    for (old, new) in expected.iter().zip(after.units()) {
        // Lease withdrawal zeroes the departing seat without a damage event.
        if old.owner.is_some() && new.owner.is_none() {
            assert_eq!(new.hp, 0);
        } else {
            assert_eq!((old.hp, old.shield), (new.hp, new.shield));
        }
    }
    hits
}

pub fn snapshot(battle: &ActiveBattle, viewer: CharId) -> Check<Vec<u8>> {
    let reply = WorldServerEnvelope::BattleUpdate(Some(BattleSnapshot::for_viewer(battle, viewer)));
    let bytes = encode_world_server(&reply)?;
    assert!(bytes.len() <= 4096);
    assert_eq!(decode_world_server(&bytes)?, reply);
    assert!(decode_world_server(&bytes[..bytes.len() - 1]).is_err());
    Ok(bytes)
}
