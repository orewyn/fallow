# ADR-0690. The mobs plugin takes the strikes of storms

## Context

Vanilla's skeleton trap is a mob that appears, which is a plugin's. Orewyn still rolls its own trap for each strike of a storm, and gives a plugin no way to turn only that off or to make a strike harmless. A cancel of `orewyn:world/lightning-strike` takes the whole strike.

## Decision

`fallow:mobs` cancels each strike of a storm in the worlds whose mobs it runs and strikes the same block itself, with a harmless bolt where it leaves a trap. A trap is the tag of its horse, so it outlives a reload and a restart.

## Consequences

The trap of Orewyn does not run while the plugin does. Other plugins hear the strike of the plugin with the cause of a command. A plugin that cancels only the strikes of storms no longer stops the bolt in these worlds, and has to cancel the command's too.
