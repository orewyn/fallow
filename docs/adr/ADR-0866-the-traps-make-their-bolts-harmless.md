# ADR-0866. The skeleton traps make the bolt of their storm harmless

## Context

[ADR-0690](ADR-0690-the-mobs-plugin-takes-the-strikes-of-storms.md) had `fallow:mobs` cancel each strike of a storm and strike the same block itself, so other plugins were to hear the cause of a command. A handler may not write while it decides, so the host refused that strike and no trap came. Orewyn no longer rolls a trap of its own, and a plugin can now make a bolt harmless in its answer to `orewyn:world/lightning-strike`.

## Decision

This replaces the part of ADR-0690 that cancels and strikes again. `fallow:mobs` leaves each strike as it is. Where it leaves a trap, it answers that the bolt is harmless, and summons the horse when it hears that the bolt came down.

## Consequences

A strike of a storm is raised once, with the cause `weather`. A plugin that cancels it stops the bolt and the trap. The horse comes just after its bolt, not before it. The bolt that springs a trap is still the plugin's own, with the cause of a command.
