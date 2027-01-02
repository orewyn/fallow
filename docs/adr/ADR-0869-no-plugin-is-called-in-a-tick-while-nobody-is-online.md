# ADR-0869. No plugin is called in a tick while nobody is online

## Context

A plugin that is called in every tick costs processor time on an idle server, and one such plugin is enough to keep the plugin threads awake.

## Decision

The tick of every plugin sleeps while nobody is online (`when = "players-online"`). No timer of one tick starts with the instance: the systems of `fallow:mobs` run in its tick, at their own intervals. The day and the weather run in the tick of `fallow:daylight`, and a timer wakes it every 100 ticks while the instance is empty, when it catches up.

## Consequences

With nobody online, the day time and the weather timers move in steps of 100 ticks, so a command can read a value that is up to 5 seconds old. Beehives, foxes, pufferfish, sheared gear, skeleton traps, phantoms and stray cats wait for a player, or for another call of `fallow:mobs`, also in forced chunks. `cargo xtask check` refuses a tick that does not sleep and a timer of one tick in `start` without a stated reason, and a test of the package `fallow` counts the calls of an empty instance.
