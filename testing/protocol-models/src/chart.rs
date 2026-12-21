//! Every chart edge comes from a concrete reachable transition. Independently
//! enumerate exact states to cross-check the checker's fingerprint count.
use crate::{
    CombatTurnAction, CombatTurnModel, CombatTurnState, action_label, node_id, operator_state_label,
};
use stateright::{Checker, Expectation, Model};
use std::collections::{BTreeSet, HashSet, VecDeque};
use std::fmt::{Debug, Write};
use std::hash::Hash;

pub(crate) trait StatechartView: Model {
    const NAME: &'static str;
    fn state(s: &Self::State) -> &'static str;
    fn step(action: Self::Action) -> &'static str;
    fn bounds(&self) -> String;
}

impl StatechartView for CombatTurnModel {
    const NAME: &'static str = "combat_turn";
    fn state(s: &CombatTurnState) -> &'static str {
        node_id(operator_state_label(s))
    }
    fn step(a: CombatTurnAction) -> &'static str {
        action_label(a)
    }
    fn bounds(&self) -> String {
        format!("1 hero, 6 AP, max_seq = {}", self.max_seq)
    }
}

/// Checked operator projection and shortest counterexamples, if any.
pub struct Report {
    /// Mermaid diagram.
    pub chart: String,
    /// Verification receipt.
    pub summary: String,
    /// False for a counterexample, unreachable witness or incomplete check.
    pub passed: bool,
}

fn project<M: StatechartView>(model: &M) -> (usize, String)
where
    M::State: Clone + Eq + Hash,
    M::Action: Copy,
{
    let properties = model.properties();
    let label = |s: &M::State| {
        let mut name = M::state(s).to_owned();
        for p in &properties {
            if matches!(p.expectation, Expectation::Always) && !(p.condition)(model, s) {
                let _ = write!(name, "_breaks_{}", p.name);
            }
        }
        name
    };
    let mut edges = BTreeSet::new();
    let mut queue = model.init_states();
    let mut visited = HashSet::new();
    for s in &queue {
        visited.insert(s.clone());
        edges.insert(format!("    [*] --> {}", label(s)));
    }
    let mut acts = Vec::new();
    while let Some(s) = queue.pop() {
        let from = label(&s);
        model.actions(&s, &mut acts);
        for a in acts.drain(..) {
            let Some(t) = model.next_state(&s, a) else {
                continue;
            };
            let to = label(&t);
            if from != to {
                edges.insert(format!("    {from} --> {to}: {}", M::step(a)));
            }
            if visited.insert(t.clone()) {
                queue.push(t);
            }
        }
    }
    let arrows = edges.into_iter().collect::<Vec<_>>().join("\n");
    (visited.len(), format!("stateDiagram-v2\n{arrows}\n"))
}

// A later violation can replace a discovery while other properties are
// still pending. On failure, stop an exact BFS at the first violating state.
fn shortest<M: Model>(model: &M, holds: fn(&M, &M::State) -> bool) -> Option<Vec<M::Action>>
where
    M::State: Clone + Eq + Hash,
    M::Action: Copy,
{
    let mut seen = HashSet::new();
    let mut queue = VecDeque::new();
    for state in model.init_states() {
        seen.insert(state.clone());
        queue.push_back((state, vec![]));
    }
    let mut actions = vec![];
    while let Some((state, path)) = queue.pop_front() {
        if !holds(model, &state) {
            return Some(path);
        }
        model.actions(&state, &mut actions);
        for a in actions.drain(..) {
            if let Some(next) = model.next_state(&state, a)
                && seen.insert(next.clone())
            {
                let mut trace = path.clone();
                trace.push(a);
                queue.push_back((next, trace));
            }
        }
    }
    None
}

pub(crate) fn check<M>(model: &M) -> Report
where
    M: StatechartView + Clone + Send + Sync + 'static,
    M::State: Eq + Clone + Hash + Send + Sync,
    M::Action: Debug + Copy + Eq,
{
    let checker = model.clone().checker().spawn_bfs().join();
    let count = checker.unique_state_count();
    let (exact, chart) = project(model);
    let mut summary = format!(
        "# {}\n\nUnique states explored: {count}\n\nBounds: {}\n\n",
        M::NAME,
        model.bounds()
    );
    let mut passed = checker.is_done() && count == exact;
    if !passed {
        let _ = writeln!(
            summary,
            "Incomplete search. Exact graph has {exact} states."
        );
    }
    for p in model.properties() {
        let path = checker.discovery(p.name);
        let ok = path.is_some() != p.expectation.discovery_is_failure();
        passed &= ok;
        let verdict = if ok { "PASS" } else { "FAIL" };
        let _ = writeln!(summary, "- {verdict} {} ({:?})", p.name, p.expectation);
        if !ok
            && matches!(p.expectation, Expectation::Always)
            && let Some(trace) = shortest(model, p.condition)
        {
            let _ = writeln!(summary, "  Shortest counterexample: {trace:?}");
        }
    }
    Report {
        chart,
        summary,
        passed,
    }
}

/// Run the named protocol to completion, including reachability checks.
pub fn verify(name: &str) -> Option<Report> {
    use crate::{
        auth_revocation_and_hotreload::Fences, combat_lifecycle_v2::Lifecycle,
        dungeon_walkable_rooms::Dungeon, paperdoll_craft_economy::Economy,
    };
    match name {
        CombatTurnModel::NAME => Some(check(&CombatTurnModel::default())),
        Fences::NAME => Some(check(&Fences)),
        Lifecycle::NAME => Some(check(&Lifecycle)),
        Dungeon::NAME => Some(check(&Dungeon)),
        Economy::NAME => Some(check(&Economy)),
        _ => None,
    }
}
