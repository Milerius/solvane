# ADR-0011 - Combat forecasts and event playback

- **Status** Accepted
- **Date** 2026-12-18
- **Task** T-027
- **Scope** Tactical simulation and presentation under ADR-0009 and ADR-0010

## Context

A legal target map alone hides the reach of a spell that needs an enemy.
World.v6 sends a complete result for each accepted action, including all
enemy turns in one update. Displaying those final positions immediately
skips the walk and can remove a defeated target before impact.

## Decision

Store tile marks separately from the predecessors that authorize local
intents. Use the same Bresenham test for casts, enemy firing positions
and previews. Terrain and living units between the endpoints block sight.
The shooter never blocks its own prospective firing position. This also
makes a blink across an intervening living unit illegal.

Expose read-only battle geometry and unit slots through `BattleView`.
The room and the wire snapshot implement this interface without changing
the serialized fields. Share directional damage, shield absorption and
push collision calculations. A forecast reports each actual loss separately,
including when health limits the final hit.

Keep a short presentation queue on the client. Each accepted update starts
from the previous authoritative unit slots. Use the event order and spent
enemy AP to attribute attacks. Cross hits share a cast and push collisions
resolve at the landing tile. Update visible health, flash, audio and captions
at impact. Hold the result for 450 ms after the final impact.

## Consequences

The newest snapshot immediately governs input. When a new action overtakes
an animation, finish outstanding effects once and start the next sequence
from the prior authoritative state. Ordinary patrol updates and restored
sessions do not replay events. The caster inference depends on the World.v6
rule that each living enemy acts once in slot order and spends one AP to
attack. A future multi-attack enemy would need explicit caster attribution.
