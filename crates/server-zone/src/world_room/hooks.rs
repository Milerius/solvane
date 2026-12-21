//! Cosmetic replies have one tick to arrive. A moved or changed audience
//! cannot inherit a pending proposal, even when it reuses an old socket.
use super::{CombatRoom, FreeWorldActor, MatchId, SpaceId};
use crate::luau_host::{Input, Proposal, Scripts};
use sim_core::{ActiveBattle, BELFRY_DUNGEON, BattleStatus, FreeWorldClock};
use std::{collections::BTreeMap, sync::Arc};
use tokio::sync::oneshot::Receiver;

enum Audience {
    Island,
    Party { run: u64, revision: u64 },
}

struct Pending {
    audience: Audience,
    due: u64,
    result: Receiver<Proposal>,
    content: [u8; 32],
}

#[derive(Default)]
pub(super) struct Hooks {
    pending: Vec<Pending>,
    pub pins: BTreeMap<MatchId, Arc<Scripts>>,
    ambient_at: u64,
}

impl FreeWorldActor {
    pub(super) fn boss_cue(&mut self, from: u8, next: &ActiveBattle) {
        let d = next.dungeon();
        if next.mob_id() != BELFRY_DUNGEON
            || next.status() != BattleStatus::Active
            || d.room != 3
            || d.run == 0
            || from == 0
            || d.phase <= from
            || next.walking()
        {
            return;
        }
        let Some(pin) = self.hooks.pins.get(&next.battle_id()).cloned() else {
            return;
        };
        let audience = Audience::Party {
            run: d.run,
            revision: d.revision,
        };
        self.submit_hook(
            Input::Belfry { from, to: d.phase },
            audience,
            &pin,
            next.rules().digest(),
        );
    }

    fn submit_hook(
        &mut self,
        input: Input,
        audience: Audience,
        scripts: &Scripts,
        content: [u8; 32],
    ) {
        if self.hooks.pending.len() >= 16 {
            return;
        }
        if let Some(result) = self.accounts.content.host.submit(scripts, input) {
            let due = self
                .world
                .resource::<FreeWorldClock>()
                .tick
                .saturating_add(1);
            self.hooks.pending.push(Pending {
                audience,
                due,
                result,
                content,
            });
        }
    }

    pub(super) fn deliver_hooks(&mut self, tick: u64) {
        if self.hooks.pending.is_empty() {
            return;
        }
        let combat = self.world.resource::<CombatRoom>();
        let current = self.accounts.content.current();
        for mut hook in std::mem::take(&mut self.hooks.pending) {
            if tick != hook.due {
                continue;
            }
            let Ok(command) = hook.result.try_recv() else {
                continue;
            };
            for session in self.sessions.values() {
                let Some(id) = session.character else {
                    continue;
                };
                let battle = combat.battle(id);
                let visible = match hook.audience {
                    Audience::Island => {
                        current.rules.digest() == hook.content
                            && battle.is_none()
                            && self.island_peers.contains(&id)
                    }
                    Audience::Party { run, revision } => battle.is_some_and(|b| {
                        b.rules().digest() == hook.content
                            && b.dungeon().run == run
                            && b.dungeon().revision == revision
                    }),
                };
                if visible && let Some(sink) = &session.out.cues {
                    let _ = sink.try_send(command);
                }
            }
        }
    }

    pub(super) fn ambient(&mut self, tick: u64) {
        if self.island_peers.is_empty() || tick < self.hooks.ambient_at {
            return;
        }
        self.hooks.ambient_at = tick.saturating_add(100);
        let crowd = match self.island_peers.len() {
            0..=4 => 0,
            5..=31 => 1,
            _ => 2,
        };
        let input = Input::Ambient {
            cycle: u8::try_from((tick / 100) % 3).unwrap_or_default(),
            crowd,
        };
        let content = self.accounts.content.current();
        self.submit_hook(
            input,
            Audience::Island,
            &content.scripts,
            content.rules.digest(),
        );
    }

    pub(super) fn cosmetics(&mut self, tick: u64) {
        self.island_peers.clear();
        let combat = self.world.resource::<CombatRoom>();
        self.island_peers.extend(
            sim_core::tick_peers(&self.world)
                .iter()
                .filter(|p| p.space == SpaceId::Dawnbreak && combat.battle(p.char_id).is_none())
                .map(|p| p.char_id),
        );
        self.deliver_hooks(tick);
        self.ambient(tick);
    }
}
