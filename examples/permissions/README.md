# fallow-example-permissions

`/permit <players> <names>` allows each name to the players, and denies a name that starts with `-`:

```
/permit Ann fallow:operator-tools.* -fallow:command.weather.clear
```

Each use replaces the one before, and lasts until the player leaves. The command needs operator level 3. The plugin is the smallest form of a permission plugin: a real one keeps groups and saves them. It answers `orewyn:world/permissions-wanted` for each player who joins, which a permission plugin must, as they run no command before. The [permissions of Fallow](../../docs/reference/permissions.md) lists the names.
