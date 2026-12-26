# i0003. Every part runs as WebAssembly

Status: accepted

## Context

[i0002.2](i0002.2-fallow-uses-webassembly-and-the-public-sdk.md) makes fallow WebAssembly until somebody has measured what that costs. The measure is the native code that orewyn runs today, on the same machine.

| Work | Native | WebAssembly | Times |
|---|---|---|---|
| Goals of one mob for a tick ([orewyn ADR i0205](https://github.com/orewyn/orewyn/blob/main/docs/adr/i0205-goals-and-brains-run-in-the-mob-s-own-code.md)) | 39 ns | 136 ns | 3.5 |
| Brain of one mob for a tick (same ADR) | 119 ns | 348 ns | 2.9 |
| 100 repeater clocks for a tick ([orewyn ADR i1532](https://github.com/orewyn/orewyn/blob/main/docs/adr/i1532-plugins-give-blocks-their-behaviour.md)) | 4.3 ms | 8.6 ms | 2.0 |
| Terrain of one chunk | 8.4 ms | 24.1 ms | 2.9 |
| `features_cost`, one worker, for each chunk | 49.5 ms | 120 ms | 2.4 |

Terrain and features are medians of five runs on a noisy machine. The blocks of 320 terrain chunks are the same both ways. One copy of the generator with features takes 44 MiB of linear memory in WebAssembly, and native workers share about 90 % of what one copy holds.

## Decision

- Every part is WebAssembly, world generation too. By the goal figures, 1,000 mobs cost about 0.1 ms more in a tick, and paths and senses stay in the core.
- World generation moves as it is. The owner decided that it need not be faster first, so for now a chunk takes 2.4 to 2.9 times as long as in orewyn. Making it faster is work of its own ([orewyn#1570](https://github.com/orewyn/orewyn/issues/1570), [orewyn#1571](https://github.com/orewyn/orewyn/issues/1571)) and blocks neither the move nor the removal from orewyn.
- A part leaves orewyn only after its cost beside the native code is measured and written down.

## Alternatives

- **Noise as a service of the host.** With the service a terrain chunk took 0.73 of the time, and with a vector kernel in the plugin 0.85. The gain is too small for a contract that only generators use.
- **Native code for the parts that lose the most.** It is not worth what a plugin gives: any admin can add it, it reloads, and a crash stays inside it.

## Consequences

- Mobs ([#9](https://github.com/orewyn/fallow/issues/9)), redstone ([#13](https://github.com/orewyn/fallow/issues/13)) and terrain ([#6](https://github.com/orewyn/fallow/issues/6)) no longer wait for issue 3.
- The mob figures are those of the ADR and were not measured again. The first mob of a plugin measures a herd of 1,000 zombies.
