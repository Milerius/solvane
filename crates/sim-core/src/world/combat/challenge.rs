//! One objective for the party, retained through reconnects and Crypt rooms.
use super::{ActiveBattle, BattleAction, BattleStatus, CombatLogEvent, Team, distance};

/// Stable challenge IDs in wire order.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[repr(u8)]
pub enum Challenge {
    /// Win without losing any party HP.
    Untouchable,
    /// Land at least one rear strike.
    Backstabber,
    /// Win within three rounds per room.
    Blitz,
    /// Finish the encounter with direct elemental spell damage.
    ElementalFinisher,
    /// Defeat an enemy in round one before any hero falls.
    FirstBlood,
    /// End every hero turn within two steps of a living opponent.
    Vanguard,
}

/// Only a completed victory pays extra.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[repr(u8)]
pub enum ChallengeStatus {
    /// Still possible.
    Active,
    /// Won and eligible.
    Completed,
    /// Irreversibly violated or lost.
    Failed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub(super) struct Objective {
    kind: Challenge,
    status: ChallengeStatus,
    achieved: bool,
}

impl Objective {
    pub(super) fn new(seed: u64) -> Self {
        use Challenge::{Backstabber, Blitz, ElementalFinisher, FirstBlood, Untouchable, Vanguard};
        let kind = match seed % 6 {
            0 => Untouchable,
            1 => Backstabber,
            2 => Blitz,
            3 => ElementalFinisher,
            4 => FirstBlood,
            _ => Vanguard,
        };
        Self {
            kind,
            status: ChallengeStatus::Active,
            achieved: false,
        }
    }

    pub(super) fn final_blow(&mut self, elemental: bool) {
        if self.kind == Challenge::ElementalFinisher {
            self.achieved = elemental;
        }
    }
}

impl ActiveBattle {
    /// The party's original roll.
    pub fn challenge(&self) -> Challenge {
        self.challenge.kind
    }

    /// The current authoritative objective state.
    pub fn challenge_status(&self) -> ChallengeStatus {
        self.challenge.status
    }

    pub(super) fn track_challenge(&mut self, before: &Self, action: BattleAction, index: usize) {
        use Challenge::{Backstabber, Blitz, ElementalFinisher, FirstBlood, Untouchable, Vanguard};
        use ChallengeStatus::{Active, Completed, Failed};
        if self.challenge.status != Active {
            return;
        }
        let victory = matches!(self.status(), BattleStatus::Victory(_));
        let final_room = !matches!(self.dungeon.room, 1 | 2);
        let failed = match self.challenge.kind {
            Untouchable => self
                .units
                .iter()
                .zip(&before.units)
                .any(|(new, old)| new.team == Team::Ally && new.hp < old.hp),
            Backstabber => {
                self.challenge.achieved |= self.events.iter().any(|e| {
                    matches!(
                        *e, CombatLogEvent::Damaged{unit,backstab:true,..}
                        if self.units[usize::from(unit)].team == Team::Enemy
                    )
                });
                victory && final_room && !self.challenge.achieved
            }
            Blitz => self.turn > 3,
            ElementalFinisher => victory && final_room && !self.challenge.achieved,
            FirstBlood => {
                if !self.challenge.achieved
                    && let Some(id) = self.events.iter().find_map(|e| {
                        if let CombatLogEvent::Defeated(id) = e {
                            Some(*id)
                        } else {
                            None
                        }
                    })
                {
                    if self.units[usize::from(id)].team == Team::Ally {
                        self.challenge.status = Failed;
                        return;
                    }
                    self.challenge.achieved = true;
                }
                self.turn > 1 && !self.challenge.achieved
            }
            Vanguard => {
                before.turn > 1
                    && action == BattleAction::CombatEndTurn
                    && !before.units.iter().any(|u| {
                        u.hp > 0
                            && u.team == Team::Enemy
                            && distance(u.pos, before.units[index].pos) <= 2
                    })
            }
        };
        if failed || self.retreated || !self.has_living(Team::Ally) {
            self.challenge.status = Failed;
        } else if victory && final_room {
            self.challenge.status = Completed;
        }
    }
}
