# ADR-0010 - Direct ownership of the local prediction resource

- **Status** Accepted
- **Date** 2026-12-18
- **Task** T-026
- **Scope** Client resource storage in ADR-0007 and tactical presentation in ADR-0009

## Context

The browser tab has a single predicted player and a single presentation state.
Its private Bevy world held one resource. It had no schedule, entities or queries.
Removing the old rigid body renderer reduced the World.v6 build from 404,249 to
400,649 bytes, leaving 8,951 bytes for the tactical client.

## Decision

Let the tab own the Bevy `ClientWorld` resource directly. Keep the shared
`FreePlayer` component, its motion methods and all reconciliation in Rust. This
removed the cost of constructing and looking up the resource through a separate
world, reducing the same build to 295,676 bytes before adding combat.

The zone remains the only owner of the room ECS and combat transitions.
Derive local target previews from the supplied mask and unit positions using
the same movement and spell checks as the zone. Keep transient effects separate
from the latest snapshot so ordinary world updates cannot replay them.

## Consequences

The tab has no local entity schedule to maintain. A future client that predicts
multiple entities can insert the resource into a world and revisit the size
budget. The wire format and the zone's persistence boundary stay unchanged.
