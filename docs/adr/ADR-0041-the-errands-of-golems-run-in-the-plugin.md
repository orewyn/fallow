# ADR-0041. The errands of copper golems run in the plugin, the minds only walk

## Context

A copper golem searches for chests, moves items, weathers and turns into a statue. All of this needs the instance. A mind sees one mob and can only ask about the ground around it.

## Decision

`fallow-mobs` runs the errands in `think`, for all golems of a batch, before the minds choose. It writes the chest that a golem goes to into the target of its senses, and the mind only walks there. The part adds what the golem does to the answers of the minds. The code is in the module `porters`, which another plugin can call.

## Consequences

The mind stays small and usable for another mob that carries. A plugin that runs golems calls `Porters::think` and `Porters::apply` around its minds, and passes on the replies of `data_read`.
