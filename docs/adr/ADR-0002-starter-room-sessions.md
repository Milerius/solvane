# ADR-0002 - Starter encounter and WebSocket sessions

- **Status** Accepted
- **Date** 2026-12-17
- **Type** Runtime architecture
- **Task** T-005

## Context

The M0 starter simulation has one allied hero and two AI opponents. The protocol has no account tickets, party slots or room selector. Multiple connections need a consistent view of the same encounter.

## Decision

A single room task owns the Bevy world and consumes a bounded queue of 128 events. The first player to join an empty room names the hero. All joined sockets share control of that hero. The actor validates the actor ID and applies the simulation rules. It resolves the entire enemy phase before publishing a snapshot. Only joined sessions receive broadcasts.

Each socket has a server-assigned session ID, a sequence counter starting at zero and a bounded reply queue. Every decoded request with a higher sequence consumes that number, including invalid actions and pings. Each update acknowledges the recipient’s own counter. An arena reset recreates the encounter and preserves the name and session counters. A full reply queue removes that session so one slow reader cannot stall other players.

The browser uses the local starter world for the pre-join preview. Once joined, it reads snapshots and sends intents. It calculates targeting hints locally without changing combat state. Message keys are translated in the browser so switching languages does not require a new session.

## Consequences

The match stays in memory across disconnects until reset or process exit. A new connection starts a new sequence scope and receives the current snapshot on join. Guest and Google preview both use the same unauthenticated handshake. Persistent identity and separate player ownership remain outside M0.
