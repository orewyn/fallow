# ADR-0043. A mount is an animal with a mind around it

## Context

A horse, donkey or mule walks, follows food and breeds as the other animals do. It also throws its rider off until it gives in, has a speed, jump and health of its own, and breeds only when tamed. One mind sees its own mob in full, and of the others only whether they are in love.

## Decision

A mount is a kind of its own: a `Steed` holds an `Animal` and what only a mount has. Its mind wraps the mind of the animal and adds the rider, the values and the baby of two kinds. A wild horse that is ridden runs about as a hurt animal does.

`settle_mounts` takes the love of each wild or ridden mount out of a batch before the minds choose, so that no tamed one has a baby with it.

The temper of a horse is in the plugin's memory.

## Consequences

No other animal changes. A plugin with mounts must call `settle_mounts`, as one with wolves calls `call_packs`. A restart or a reload of the plugin makes a wild horse as hard to tame as before its first rider. Food raises no temper.
