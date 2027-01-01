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
| `/ban-ip <address> [reason]`, `/pardon-ip <address>` | Bans an address, or lifts the ban |
| `/banlist [players\|ips]` | Shows the bans |
| `/whitelist on\|off\|list\|reload\|add <name>\|remove <name>` | Manages the whitelist |

Each needs operator level 3, or the permission `fallow:command.<name>` from a permission plugin. The console and RCON run them too. A player can be away: in online mode the instance looks the name up. Turn one off by its ID in `[plugins]`, or by its name in `commands.disabled`.

## What differs from vanilla

- `/ban-ip` takes an address, not a player's name.
- `/op`, `/ban`, `/pardon` and `/whitelist` do not take selectors yet.
- Changes show after the tick in which the command runs.

The first two need a newer Orewyn ([orewyn#3680](https://github.com/orewyn/orewyn/issues/3680)).
