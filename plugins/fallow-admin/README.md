<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="Fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-admin

by Orewyn

Vanilla's commands that operate an instance, one plugin for each: `fallow:commands/<name>`. With the feature `library` it exports no plugin, so any plugin can link what a command does.

## A package of its own

These plugins have the permission `host:access/write`, which lets them change who may join and who is an operator. Every plugin in a package has the permissions of all, so `fallow.wasm` does not hold them. Install `fallow-admin.wasm` beside it.

## Commands

| Command | Does |
|---|---|
| `/op <name>`, `/deop <name>` | Gives or takes operator status |
| `/kick <targets> [reason]` | Disconnects players |
| `/ban <targets> [reason]`, `/pardon <name>` | Bans players, or lifts a ban |
| `/ban-ip <address\|name> [reason]`, `/pardon-ip <address>` | Bans an address, or that of a player who is online, or lifts the ban |
| `/banlist [players\|ips]` | Shows the bans |
| `/whitelist on\|off\|list\|reload\|add <name>\|remove <name>` | Manages the whitelist |

A `<name>` or `<targets>` is a player's name or a selector. The targets of `/kick` must be online.

Each needs operator level 3, or the permission `fallow:command.<name>` from a permission plugin. The console and RCON run them too. A player can be away: in online mode the instance looks the name up. Turn one off by its ID in `[plugins]`, or by its name in `commands.disabled`.

## What differs from vanilla

- `/ban-ip` takes an address or the name of a player who is online, not a selector.
- Changes show after the tick in which the command runs.
