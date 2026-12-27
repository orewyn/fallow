# ADR-0024. The spawn lists are tables of the part

Status: accepted

## Context

orewyn asks the plugin that runs a world's mobs which mobs appear in each biome and structure, and reads no other list there. The lists can be tables in `fallow-mobs`, or the plugin can read them from the extracted vanilla data with `host:vanilla-data/read`.

## Decision

- The lists are tables in `fallow-mobs`, exported as `spawn_lists`, so that another plugin can change them.
- A test compares them with the vanilla data, so that a new version of the game cannot change the data unseen.
- They hold every animal of vanilla, also those that the part does not run. They hold no monster, as the part runs none.

## Consequences

The plugin needs no permission to read files. A biome that a data pack adds or changes keeps the tables' lists, or none. A world that names `fallow:mobs` gets no monster by itself until the part has monsters.
