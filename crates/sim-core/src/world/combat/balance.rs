//! Typed native rule view. Tables, paths and publication never enter the simulation.
//! Only changed rows are serialized with a battle, so old saves use compiled defaults.
use super::{ActiveBattle, ClassSpell, CombatRoom, spell_rule};
use serde::{Deserialize, Serialize};

/// Immutable activation and canonical digest, plus bounded differences from the ABI.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BattleRules {
    version: u64,
    digest: [u8; 32],
    changes: Vec<(u8, [u8; 21])>,
}

impl BattleRules {
    /// Lower all 72 active IDs in canonical order, retaining the structural program.
    pub fn compile(
        version: u64,
        digest: [u8; 32],
        rows: &[[u8; 21]],
    ) -> Result<Self, &'static str> {
        if version == 0 || rows.len() != 72 {
            return Err("invalid_catalog");
        }
        let mut changes = vec![];
        for (id, &row) in (32_u8..104).zip(rows) {
            let compiled = spell_rule(id).ok_or("unknown_spell")?;
            if !valid(&row, compiled) {
                return Err("invalid_spell_balance");
            }
            if &row != compiled {
                changes.push((id, row));
            }
        }
        Ok(Self {
            version,
            digest,
            changes,
        })
    }

    /// The activation sequence, with zero reserved for legacy checkpoints.
    pub fn version(&self) -> u64 {
        self.version
    }

    /// Identity of the public rules independently of rollout order.
    pub fn digest(&self) -> [u8; 32] {
        self.digest
    }

    /// Production v14 prediction requires parity with the compiled program.
    pub fn parity(&self) -> bool {
        self.changes.is_empty()
    }

    /// Check serde input before using an archived rule view.
    pub fn valid(&self) -> bool {
        if self.version == 0 {
            return self == &Self::default();
        }
        self.changes.windows(2).all(|p| p[0].0 < p[1].0)
            && self
                .changes
                .iter()
                .all(|(id, r)| spell_rule(*id).is_some_and(|base| base != r && valid(r, base)))
    }

    /// Apply only the costs, legal distance and bounded health effects of this activation.
    pub fn tune(&self, mut spell: ClassSpell) -> ClassSpell {
        if let Ok(i) = self.changes.binary_search_by_key(&spell.id, |(id, _)| *id) {
            let r = &self.changes[i].1;
            spell.ap_cost = r[0];
            spell.lp_cost = r[2];
            spell.min_range = r[3];
            spell.max_range = r[4];
            for &[op, n] in r[13..].as_chunks::<2>().0 {
                match op {
                    1 => spell.damage = n.into(),
                    2 => spell.heal = n.into(),
                    3 => spell.shield = n.into(),
                    _ => {}
                }
            }
        }
        spell
    }
}

fn valid(row: &[u8; 21], base: &[u8; 21]) -> bool {
    if !(1..=6).contains(&row[0])
        || row[1] != base[1]
        || row[2] > 6
        || row[3] > row[4]
        || row[4] > 12
        || row[5..13] != base[5..13]
        || (row[8] == 2 && row[4] != 0)
        || (matches!(row[8], 0 | 3) && row[3] == 0)
        || (row[7] == 2 && row[3] == row[4] && !row[4].is_multiple_of(2))
    {
        return false;
    }
    for i in [13, 15, 17, 19] {
        let amount = row[i + 1];
        if row[i] != base[i]
            || match row[i] {
                1..=3 => !(1..=100).contains(&amount),
                _ => amount != base[i + 1],
            }
        {
            return false;
        }
    }
    true
}

impl CombatRoom {
    /// Select rules for the next new placement. Existing seats retain their own view.
    pub fn activate(&mut self, rules: BattleRules) {
        self.rules = rules;
    }
}

impl ActiveBattle {
    /// Pinned native activation for recovery and server forecasts.
    pub fn rules(&self) -> &BattleRules {
        &self.rules
    }

    /// Activation sequence at admission.
    pub fn content_version(&self) -> u64 {
        self.rules.version()
    }
}

#[cfg(test)]
#[test]
fn archived_changes_are_canonical_sorted_and_unambiguous() -> Result<(), &'static str> {
    let mut rows = (32..104)
        .map(|id| spell_rule(id).copied().ok_or("missing spell"))
        .collect::<Result<Vec<_>, _>>()?;
    let base = rows[0];
    for i in [0, 71] {
        rows[i][0] = rows[i][0] % 6 + 1;
    }
    let pin = BattleRules::compile(7, [1; 32], &rows)?;
    assert!(pin.valid());
    assert_eq!(pin.changes.len(), 2);
    for case in 0..6 {
        let mut bad = pin.clone();
        match case {
            0 => bad.changes.reverse(),
            1 => bad.changes[1] = bad.changes[0],
            2 => bad.changes[0].1 = base,
            3 => bad.changes[0].0 = 0,
            4 => bad.changes[1].1[0] = 7,
            _ => bad.version = 0,
        }
        assert!(!bad.valid());
    }
    let legacy = BattleRules::default();
    assert!(legacy.valid());
    assert!(
        !BattleRules {
            digest: [1; 32],
            ..legacy
        }
        .valid()
    );
    Ok(())
}
