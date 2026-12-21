//! Two independent safety projections. Revocation never writes a rules handle,
//! and publication never writes an epoch. Unrelated steps stutter. A rejected
//! admission creates no battle and cannot change another battle's pin.
mod content;
mod fence;

use crate::chart::StatechartView;
use content::{Command, Store};
use fence::{Request, Sessions};
use stateright::{Model, Property};

#[derive(Clone, Copy)]
pub(crate) struct Fences;

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
enum Outcome {
    #[default]
    None,
    Rejected,
    Saved(u8),
    Stale,
}

impl Outcome {
    fn committed(proof: u8, at_write: u8) -> Self {
        if proof == at_write {
            Self::Saved(proof)
        } else {
            Self::Stale
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) struct State(Projection);

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Projection {
    Auth(Sessions),
    Content(Store),
}
use Projection::{Auth, Content};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Action {
    Auth(Request),
    Content(Command),
}

impl Model for Fences {
    type State = State;
    type Action = Action;

    fn init_states(&self) -> Vec<State> {
        vec![
            State(Auth(Sessions::initial(true))),
            State(Auth(Sessions::initial(false))),
            State(Content(Store::initial())),
        ]
    }

    fn actions(&self, s: &State, out: &mut Vec<Action>) {
        match s.0 {
            Auth(_) => Sessions::actions(out),
            Content(_) => Store::actions(out),
        }
    }

    fn next_state(&self, s: &State, action: Action) -> Option<State> {
        let next = match (s.0, action) {
            (Auth(a), Action::Auth(op)) => Auth(a.step(op)?),
            (Content(c), Action::Content(op)) => Content(c.step(op)?),
            _ => return None,
        };
        (next != s.0).then_some(State(next))
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![
            Property::always(
                "no_stale_http_commit",
                |_, s: &State| !matches!(s.0, Auth(a) if a.http_result == Outcome::Stale),
            ),
            Property::always(
                "no_stale_ws_intent",
                |_, s: &State| !matches!(s.0, Auth(a) if a.ws_result == Outcome::Stale || !a.dispatch_safe()),
            ),
            Property::always(
                "no_zombie_after_fence",
                |_, s: &State| !matches!(s.0, Auth(a) if !a.fenced()),
            ),
            Property::always(
                "stale_transport_closes_on_poll",
                |_, s: &State| !matches!(s.0, Auth(a) if !a.transport_fenced()),
            ),
            Property::always(
                "only_valid_publication",
                |_, s: &State| !matches!(s.0, Content(c) if !c.valid()),
            ),
            Property::always(
                "active_battle_pin_immutable",
                |_, s: &State| !matches!(s.0, Content(c) if !c.pinned()),
            ),
            Property::always(
                "latest_valid_at_admission",
                |_, s: &State| !matches!(s.0, Content(c) if c.stale_start),
            ),
            Property::sometimes(
                "two_sockets_await_eviction",
                |_, s: &State| matches!(s.0, Auth(a) if a.two_stale()),
            ),
            Property::sometimes(
                "fresh_http_and_ws_after_two_fences",
                |_, s: &State| matches!(s.0, Auth(a) if a.fresh()),
            ),
            Property::sometimes(
                "publication_during_admission",
                |_, s: &State| matches!(s.0, Content(c) if c.overlapped()),
            ),
            Property::sometimes(
                "invalid_reload_with_distinct_active_pins",
                |_, s: &State| matches!(s.0, Content(c) if c.split() && c.rejected),
            ),
        ]
    }
}

impl StatechartView for Fences {
    const NAME: &'static str = "auth_revocation_and_hotreload";

    fn bounds(&self) -> String {
        "Independent projections: one owner, two epoch bumps, two sockets, one HTTP edit and one actor write. Two battles, one serialized writer, cyclic fresh versions.".into()
    }

    fn state(s: &State) -> &'static str {
        match s.0 {
            Auth(a) if a.pending() => "NoticePending",
            Auth(a) if a.two_open() => "TwoSessions",
            Auth(_) => "Serving",
            Content(c) => c.label(),
        }
    }

    fn step(action: Action) -> &'static str {
        match action {
            Action::Auth(Request::Logout) => "logout",
            Action::Auth(Request::GuestUpgrade) => "upgrade guest",
            Action::Auth(Request::ResetPassword) => "reset password",
            Action::Auth(Request::Admit(_)) => "admit",
            Action::Auth(Request::ReconcileLag) => "reconcile lag",
            Action::Auth(_) => "revoke account",
            Action::Content(Command::ReloadContent(_)) => "reload",
            Action::Content(Command::Validate) => "validate",
            Action::Content(Command::Archive(_)) => "persist",
            Action::Content(Command::Publish) => "swap",
            Action::Content(Command::StartBattle(_)) => "select rules",
            Action::Content(Command::CommitPlacement(_)) => "commit placement",
            Action::Content(Command::Join(_)) => "join placement",
            Action::Content(Command::Ready(_)) => "ready",
            Action::Content(Command::EndBattle(_)) => "finish",
        }
    }
}
