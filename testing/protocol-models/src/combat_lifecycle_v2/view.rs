//! Labels and bounds of the rendered chart.
use super::{Action, Battle, Lifecycle, Phase};
use crate::chart::StatechartView;

impl StatechartView for Lifecycle {
    const NAME: &'static str = "combat_lifecycle_v2";
    fn bounds(&self) -> String {
        "One 2 vs 2 patrol with a companion and one rematch, public board IDs 8..13, four placement cells, Ways 32/40, lethal or surviving hits, 20/30s deadlines, cyclic retries".into()
    }
    fn state(s: &Battle) -> &'static str {
        match s.phase {
            Phase::Placement => "Placement",
            Phase::Active if s.grace != 0 => "GracePeriod",
            Phase::Active => "TakingTurns",
            Phase::Victory => "Victory",
            Phase::Defeat => "Defeat",
            Phase::Retreat => "Retreat",
        }
    }
    fn step(a: Action) -> &'static str {
        match a {
            Action::Deploy(..) => "all ready",
            Action::Disconnect(_) => "connection lost",
            Action::Reconnect(_) => "resume seat",
            Action::Recover => "restore checkpoint",
            Action::PlacementTimeout => "placement timeout",
            Action::Expire(_) | Action::ExpireAll => "grace expired",
            Action::Rematch => "new reservation",
            Action::Retreat(_) => "withdraw",
            Action::End(_) => "enemy response",
            _ => "last enemy down",
        }
    }
}
