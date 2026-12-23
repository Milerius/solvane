//! Three sockets compete for two slots. A join starts a new sequence scope.
//! Each motion request represents one proposed edge of a route.

use sim_core::FreeWorldMap as Map;
use stateright::{Model, Property};

type Cell = (u16, u16);
/// Bank, west approach, corner, bridge, blocked rail and pond.
type Site = [Cell; 6];

/// The first place of this shape on the exported map. Its diagonal from the bank
/// to the corner would clip the rail despite both endpoints being clear.
fn site() -> Site {
    let around = |(x, z)| {
        [
            (x, z),
            (x - 1, z),
            (x - 1, z + 1),
            (x + 1, z),
            (x, z + 1),
            (x + 2, z + 2),
        ]
    };
    (1..1022)
        .flat_map(|z| (1..1022).map(move |x| around((x, z))))
        .find(|site| site.map(walkable) == [true, true, true, true, false, false])
        .unwrap_or_default()
}

const CAPACITY: usize = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Fault {
    None,
    AcceptRetry,
    AdmitOverflow,
    SkipCollision,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Player {
    seq: u8,
    cell: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub(super) struct State {
    players: [Option<Player>; CAPACITY + 1],
    // Retain the last accepted edge so even a duplicate with no effect is observable.
    transition: Option<(Player, Player)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Action {
    Join(usize),
    Leave(usize),
    Deliver { slot: usize, seq: u8, target: usize },
}

pub(super) struct Room {
    fault: Fault,
    site: Site,
    edges: [[bool; 6]; 6],
}

impl Room {
    pub(super) fn new(fault: Fault) -> Self {
        // Exercise the production BFS. The safety property independently checks
        // displacement and both side cells against the exported terrain.
        let site = site();
        let edges = site.map(|from| {
            site.map(|to| Map::find_path(kernel::SpaceId::Exterior, from, to).len() == 1)
        });
        Self { fault, site, edges }
    }
}

fn walkable((x, z): Cell) -> bool {
    let (x, z) = Map::cell_center_mm(kernel::SpaceId::Exterior, x, z);
    Map::surface_at_mm(kernel::SpaceId::Exterior, x, z).is_walkable()
}

fn legal_step((x, z): Cell, (nx, nz): Cell) -> bool {
    x.abs_diff(nx) <= 1
        && z.abs_diff(nz) <= 1
        && walkable((nx, nz))
        && walkable((x, nz))
        && walkable((nx, z))
}

impl Model for Room {
    type State = State;
    type Action = Action;

    fn init_states(&self) -> Vec<State> {
        vec![State::default()]
    }

    fn actions(&self, state: &State, actions: &mut Vec<Action>) {
        for (slot, player) in state.players.iter().enumerate() {
            if player.is_none() {
                actions.push(Action::Join(slot));
                continue;
            }
            actions.push(Action::Leave(slot));
            // Include zero, duplicates, gaps and stale deliveries.
            for seq in 0..=3 {
                for target in 0..self.site.len() {
                    actions.push(Action::Deliver { slot, seq, target });
                }
            }
        }
    }

    fn next_state(&self, state: &State, action: Action) -> Option<State> {
        let mut next = *state;
        next.transition = None;
        match action {
            Action::Join(slot) => {
                if self.fault != Fault::AdmitOverflow
                    && state.players.iter().flatten().count() >= CAPACITY
                {
                    return None;
                }
                next.players[slot] = Some(Player { seq: 1, cell: 0 });
            }
            Action::Leave(slot) => next.players[slot] = None,
            Action::Deliver { slot, seq, target } => {
                let before = state.players[slot]?;
                if self.fault != Fault::AcceptRetry && seq <= before.seq {
                    return None;
                }
                let cell = if self.fault == Fault::SkipCollision || self.edges[before.cell][target]
                {
                    target
                } else {
                    before.cell
                };
                let after = Player { seq, cell };
                next.players[slot] = Some(after);
                next.transition = Some((before, after));
            }
        }
        Some(next)
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![
            Property::always("monotonic_session_sequence", |_, s: &State| {
                s.transition
                    .is_none_or(|(before, after)| after.seq > before.seq)
            }),
            Property::always("bounded_membership", |_, s: &State| {
                s.players.iter().flatten().count() <= CAPACITY
            }),
            Property::always("legal_position_transition", |room: &Self, s: &State| {
                let mut standing = s.players.iter().flatten();
                standing.all(|p| walkable(room.site[p.cell]))
                    && s.transition.is_none_or(|(before, after)| {
                        legal_step(room.site[before.cell], room.site[after.cell])
                    })
            }),
        ]
    }
}
