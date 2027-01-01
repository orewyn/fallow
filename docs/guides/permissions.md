# Give and deny commands

A permission plugin allows or denies each command of Fallow to single players. Without one, the operator level decides, as in vanilla. The [permissions page](../reference/permissions.md) lists each name and its level.

1. Install a permission plugin. [`examples/permissions`](../../examples/permissions) is the smallest one.
2. Allow or deny names with it:

```
/permit Ann fallow:command.weather.* -fallow:command.weather.thunder
```

`Ann` may now run `/weather clear` and `/weather rain` without being an operator, and not `/weather thunder`. A denial holds for operators, also through `/execute run` and `/return run`.

A function that a player calls keeps that player's denials, and runs the other commands at the level of functions, even one above the player's own ([orewyn#3592](https://github.com/orewyn/orewyn/pull/3592)). An older Orewyn ignores the denials: there, deny `orewyn:command.function`. A sign, and a function that the instance runs by itself, such as on each tick, run commands up to their own level whoever is denied.

An admin can change the level that a permission needs with [`commands.permissions`](https://github.com/orewyn/orewyn/blob/main/docs/guides/commands.md#turn-commands-off-and-change-levels) in the instance's config.
