//! One owner's stripe and two distinct socket IDs. The writer is ordered by
//! savepoint. Only durable epoch bumps produce notices (`reactor::process`).
//! The actor cannot consume a notice while awaiting an in-flight command.
use super::Outcome;
use Request::{
    Admit, CommitIntent, Dispatch, GuestUpgrade, LockAndCheck, Logout, PollTransport, QueueBuild,
    ReconcileLag, ResetPassword, RevokeAccount, Send, Upgrade, VerifyHttp, WriteHttp,
};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash)]
enum Socket {
    #[default]
    Vacant,
    Upgrading(u8),
    Open(u8),
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash)]
enum Http {
    #[default]
    Idle,
    Verified(u8),
    Locked(u8),
    Queued(u8),
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash)]
pub(super) struct Sessions {
    epoch: u8,
    delivered: u8,
    guest: bool,
    http: Http,
    sockets: [Socket; 2],
    transports: [Option<u8>; 2],
    frame: Option<usize>,
    writing: Option<u8>,
    pub(super) http_result: Outcome,
    pub(super) ws_result: Outcome,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Request {
    VerifyHttp,
    LockAndCheck,
    WriteHttp,
    QueueBuild,
    Upgrade(usize),
    Admit(usize),
    PollTransport(usize),
    Send(usize),
    Dispatch,
    CommitIntent,
    Logout,
    ResetPassword,
    GuestUpgrade,
    RevokeAccount,
    ReconcileLag,
}

impl Sessions {
    pub(super) fn initial(guest: bool) -> Self {
        Self {
            guest,
            ..Self::default()
        }
    }

    pub(super) fn actions(out: &mut Vec<super::Action>) {
        out.extend(
            [
                VerifyHttp,
                LockAndCheck,
                WriteHttp,
                QueueBuild,
                Upgrade(0),
                Upgrade(1),
                Admit(0),
                Admit(1),
                PollTransport(0),
                PollTransport(1),
                Send(0),
                Send(1),
                Dispatch,
                CommitIntent,
                Logout,
                ResetPassword,
                GuestUpgrade,
                RevokeAccount,
                ReconcileLag,
            ]
            .map(super::Action::Auth),
        );
    }

    pub(super) fn step(mut self, action: Request) -> Option<Self> {
        let signed_in = !self.guest || self.epoch == 0;
        let ready = self.writing.is_none() && self.delivered == self.epoch;
        match action {
            VerifyHttp | LockAndCheck | QueueBuild | WriteHttp => self.edit(action)?,
            // world_ws::upgrade subscribes before validation. Connect can be
            // delayed past a notice and must independently validate at admit.
            Upgrade(i)
                if signed_in && self.sockets[i] == Socket::Vacant && self.frame != Some(i) =>
            {
                self.sockets[i] = Socket::Upgrading(self.epoch);
                self.transports[i] = Some(self.epoch);
            }
            Admit(i) if ready => {
                let Socket::Upgrading(proof) = self.sockets[i] else {
                    return None;
                };
                self.sockets[i] = if proof == self.epoch {
                    Socket::Open(proof)
                } else {
                    self.transports[i] = None;
                    Socket::Vacant
                };
            }
            // world_ws::invalidated also cancels a pre-join or blocked send.
            // A queued Connect still has to pass the actor's admission check.
            PollTransport(i) if self.transports[i]? < self.epoch => {
                self.transports[i] = None;
            }
            Send(i)
                if self.transports[i].is_some()
                    && self.frame.is_none()
                    && matches!(self.sockets[i], Socket::Open(_)) =>
            {
                self.frame = Some(i);
            }
            // Biased receive, lookup by socket ID, then await the scoped writer.
            Dispatch if ready => {
                let i = self.frame.take()?;
                if let Socket::Open(proof) = self.sockets[i] {
                    self.writing = Some(proof);
                } else {
                    self.ws_result = Outcome::Rejected;
                }
            }
            CommitIntent => {
                let proof = self.writing.take()?;
                self.ws_result = if proof == self.epoch {
                    Outcome::committed(proof, self.epoch)
                } else {
                    Outcome::Rejected
                };
            }
            Logout | ResetPassword | GuestUpgrade if signed_in => self.revoke(action)?,
            RevokeAccount | ReconcileLag
                if self.writing.is_none() && self.delivered < self.epoch =>
            {
                self.deliver(action);
            }
            _ => return None,
        }
        Some(self)
    }

    fn edit(&mut self, action: Request) -> Option<()> {
        match action {
            // limits::admit, then Auth::write_session checks again under edit_lock.
            VerifyHttp if (!self.guest || self.epoch == 0) && self.http == Http::Idle => {
                self.http = Http::Verified(self.epoch);
            }
            LockAndCheck => {
                let Http::Verified(proof) = self.http else {
                    return None;
                };
                if proof == self.epoch {
                    self.http = Http::Locked(proof);
                } else {
                    self.http = Http::Idle;
                    self.http_result = Outcome::Rejected;
                }
            }
            // A cancelled handler can drop its stripe after try_send(Build).
            // edit_build must still use DbReactor::for_session at execution.
            QueueBuild => {
                let Http::Locked(proof) = self.http else {
                    return None;
                };
                self.http = Http::Queued(proof);
            }
            WriteHttp => {
                self.http_result = match self.http {
                    Http::Locked(proof) => Outcome::committed(proof, self.epoch),
                    Http::Queued(proof) if proof == self.epoch => {
                        Outcome::committed(proof, self.epoch)
                    }
                    Http::Queued(_) => Outcome::Rejected,
                    _ => return None,
                };
                self.http = Http::Idle;
            }
            _ => return None,
        }
        Some(())
    }

    fn revoke(&mut self, cause: Request) -> Option<()> {
        // identity::{logout, reset_password, register} take the same stripe.
        // Collapse successful credential work to api.rs::identity_write.
        if self.epoch >= 2
            || matches!(self.http, Http::Locked(_))
            || (cause == Request::GuestUpgrade && !self.guest)
            || (cause == Request::ResetPassword && self.guest)
        {
            return None;
        }
        self.guest &= cause != Request::GuestUpgrade;
        self.epoch += 1;
        Some(())
    }

    fn deliver(&mut self, action: Request) {
        // driver::revoke calls leave -> release -> out.close and removes all
        // older seats. Lag resubscribes before taking a fresh epoch snapshot.
        self.delivered = if action == Request::ReconcileLag {
            self.epoch
        } else {
            self.delivered + 1
        };
        for (i, socket) in self.sockets.iter_mut().enumerate() {
            if matches!(*socket, Socket::Open(e) if e < self.delivered) {
                *socket = Socket::Vacant;
                self.transports[i] = None;
            }
        }
    }

    pub(super) fn transport_fenced(self) -> bool {
        self.transports.into_iter().enumerate().all(|(i, e)| {
            e.is_none_or(|epoch| epoch == self.epoch)
                || self
                    .step(PollTransport(i))
                    .is_some_and(|next| next.transports[i].is_none())
        })
    }

    pub(super) fn fenced(self) -> bool {
        self.sockets
            .iter()
            .all(|s| !matches!(s, Socket::Open(e) if *e < self.delivered))
    }

    pub(super) fn dispatch_safe(self) -> bool {
        self.writing.is_none_or(|e| e >= self.delivered)
    }

    pub(super) fn pending(self) -> bool {
        self.delivered < self.epoch
    }

    pub(super) fn two_open(self) -> bool {
        self.sockets == [Socket::Open(self.epoch); 2]
    }

    pub(super) fn two_stale(self) -> bool {
        self.sockets
            .iter()
            .all(|s| matches!(s, Socket::Open(e) if *e < self.epoch))
    }

    pub(super) fn fresh(self) -> bool {
        self.delivered == 2
            && self.two_open()
            && self.ws_result == Outcome::Saved(2)
            && self.http_result == Outcome::Saved(2)
    }
}
