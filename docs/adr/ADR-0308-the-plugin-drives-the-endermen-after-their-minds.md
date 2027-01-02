# ADR-0308. The plugin drives the endermen after their minds

## Context

An enderman goes for who looks at its eyes, teleports, carries blocks and gets away from projectiles. A mind of a mob sees neither where a player looks nor what they wear, and it can ask for no block by name. Recorded cases held blocks and screens only, and an enderman shows in neither.

## Decision

An enderman has the mind of a mob that bites whom it is told to. `Hostile` has `provoked`, so that it looks for nobody. After the minds choose, the plugin sets its target, reads the players and the blocks, and adds the teleport and the block that it carries. The rules that name no mob are in the library: the look, the temper, where to teleport and where to take up or set down a block.

A recorded case can run a command and ask whether a condition of `execute if` holds, in vanilla and in the instance.

## Consequences

The endermen of a world cost calls to the instance in each tick that the minds of mobs alone would not. A case with an `ask` step can hold any mob to vanilla, as far as both games know the condition.
