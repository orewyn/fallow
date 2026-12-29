# ADR-0050. Data commands wait for the ones before them

## Context

The data of an entity or a command storage is read a tick after it is asked, and a block entity shows a change from the next tick. The lines of a function run in one tick, so each would read what was there before the others.

## Decision

The `/data` plugin runs a command only when the earlier ones that change what it reads are done. It asks for the data then, and it keeps the block entities that it changed until the tick ends.

## Consequences

A function with many commands on one target takes a tick for each. Other commands on the same data in the same function do not wait for them.
