# ADR-0042. A mind and its plugin share notes

Status: accepted

## Context

An axolotl plays dead when it is hurt and dries out on land. A mind sees one mob each tick: whether it was hurt, but not by what, how much health it has or whether it may hurt itself. The plugin hears the events of damage and death and can call on the instance, but does not choose what a mob does.

## Decision

- The mind of an amphibian shares notes with the plugin that made it: whether it is in water, written by the mind, and the ticks for which it plays dead, written by the plugin.
- The rules that need events or calls (playing dead, drying out, the help for a player) are a module of the part, `axolotls`, that the plugin runs. It names the mob, and the behaviour beside it names none.
- The health of an axolotl is counted from the damage that the plugin hears of.

## Consequences

- A plugin that links only the behaviours gets an amphibian that swims, hunts and breeds. For playing dead, drying out and helping, it also runs `Axolotls`.
- A restart or a reload forgets the counts, so a hurt axolotl counts as healthy again.
- When orewyn gives a sense of a mob's health and air, the counts go.
