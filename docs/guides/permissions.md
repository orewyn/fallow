# Give and deny commands

A permission plugin allows or denies each command of Fallow to single players. Without one, the operator level decides, as in vanilla. The [permissions page](../reference/permissions.md) lists each name and its level.

1. Install a permission plugin. [`examples/permissions`](../../examples/permissions) is the smallest one.
2. Allow or deny names with it:

```
/permit Ann fallow:command.weather.* -fallow:command.weather.thunder
```

`Ann` may now run `/weather clear` and `/weather rain` without being an operator, and not `/weather thunder`. A denial holds for operators, also through `/execute run` and `/return run`.

A sign or a data pack function runs commands up to its own level, whoever is denied. A function that a player calls will keep that player's denials once Orewyn does so ([orewyn#3578](https://github.com/orewyn/orewyn/issues/3578)). Until then, deny `orewyn:command.function` to keep a player from calling functions.

An admin can change the level that a permission needs with [`commands.permissions`](https://github.com/orewyn/orewyn/blob/main/docs/guides/commands.md#turn-commands-off-and-change-levels) in the instance's config.
