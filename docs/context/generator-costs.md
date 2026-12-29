# What is left of the generator costs that orewyn listed

orewyn measured ten costs in the generator that it held itself. This is what each of them costs in `fallow:world-gen` ([#398](https://github.com/orewyn/fallow/issues/398)). Measured on 2026-12-29 at fallow `eadc27f` and orewyn `e9689e2`, on a 4 vCPU cloud host.

`fallow:world-gen` pregenerates 1,024 chunks at 183 chunks/s (mean of seeds 1 to 5, 19 ms of CPU for each chunk). Its terrain step takes 45.6 million instructions a chunk, natively. A cost is **too small** for an issue when removing all of it would save less than about 2% of the CPU of pregeneration.

| orewyn issue | Cost | Today | Verdict |
|---|---|---|---|
| [#353](https://github.com/orewyn/orewyn/issues/353) | Surface rules for each block | 4.1 million instructions a chunk without ore veins, fill loop not counted (12.6 million with it in orewyn). 7.4% of CPU | [#504](https://github.com/orewyn/fallow/issues/504) |
| [#354](https://github.com/orewyn/orewyn/issues/354) | Column tops ask the aquifer about air | 3.3 million a chunk in 7,300 calls (5.2 million and 66,000 in orewyn). 2.3% of CPU | [#505](https://github.com/orewyn/fallow/issues/505) |
| [#356](https://github.com/orewyn/orewyn/issues/356) | Terrain buffers allocated for each chunk | 585 allocations and 1.72 MB a chunk (1,367 and 2.76 MB in orewyn). Allocating and freeing in the terrain step is 1.1% of CPU | Too small |
| [#359](https://github.com/orewyn/orewyn/issues/359) | Shifted climate noise sampled point by point | 0.87 million a chunk, under orewyn's target of 1 million | Gone |
| [#360](https://github.com/orewyn/orewyn/issues/360) | Bounds asked for each layer to find the height | 1.15 million a chunk in 17 calls (2.4 million in orewyn). About 1% of CPU | Too small |
| [#368](https://github.com/orewyn/orewyn/issues/368) | Structure templates and starts read by each worker | Templates are 2.0% of CPU, all starts 2.8%. Each instance still reads its own, so sharing them between 4 threads would save about 2% at most | Too small |
| [#369](https://github.com/orewyn/orewyn/issues/369) | Beard near a structure | A chunk with a beard costs 1.8 times one without (orewyn's target: 1.3) | [#506](https://github.com/orewyn/fallow/issues/506) |
| [#371](https://github.com/orewyn/orewyn/issues/371) | Carver tunnels simulated for each chunk | 1.7% of CPU | Too small |
| [#1511](https://github.com/orewyn/orewyn/issues/1511) | One chunk made on one worker | A chunk asked alone takes 9 decorations instead of 84 ([ADR-0032](../adr/ADR-0032-served-chunks-are-decorated-in-the-order-they-are-asked-for.md)). A fresh world makes 2 by 2 chunks in 0.6 s | Gone |
| [#1560](https://github.com/orewyn/orewyn/issues/1560) | Eight separate areas at once | Copying jigsaw lists, 13% of samples in orewyn, is under 0.1%. The tick time of orewyn's scenario was not measured here | Gone |

## How it was measured

- Speed: `cargo xtask bench-world-gen --seeds 5 --size 32` ([guide](../guides/benchmarks.md)).
- Shares of CPU: `perf` samples, with wasmtime's perf map, of an instance that pregenerates the same square for seeds 1 to 3.
- Instructions: callgrind over the native test `chunk_cost` (161 chunks of seed 1, structures on, `carvers` step), built with `CARGO_PROFILE_RELEASE_STRIP=false CARGO_PROFILE_RELEASE_DEBUG=1`. `--dump-after='*TerrainGenerator>::generate_bearded'` counts chunks with and without a beard apart.
- Allocations: DHAT over the same test, the allocations under `generate_bearded`.
