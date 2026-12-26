# Benchmarks

## World generation

```sh
cargo xtask bench-world-gen
```

For each seed from 1 to 50 it starts a new release instance with `fallow:world-gen`, and has [`pregenerate`](https://github.com/orewyn/orewyn/blob/main/docs/guides/worlds.md#generate-a-world-ahead-of-its-players) make 32 by 32 chunks (1,024) of the overworld, with vanilla lighting, saved as Anvil. It builds the instance of the SDK commit in `Cargo.lock`, so instance and package match. It needs what the tests need, Java 25 or newer (`JAVA=<path>`) for the vanilla data, and Linux, because it reads `/proc`.

Options: `--seeds N`, `--first-seed N`, `--size CHUNKS` (the side of the square, even) `--generator ID` and `--generation-threads N` (`tick.generation-threads`; 0, the default, is one for each core). A large square can run the generator out of memory ([#100](https://github.com/orewyn/fallow/issues/100)).

`--generator vanilla:overworld` measures the generator that orewyn held itself, on the same seeds, to compare with. orewyn removed it after 44d89e6, so this needs an SDK commit up to that one.

| Metric | What it is |
|---|---|
| chunks/s | Chunks of the square divided by the time from the command until the last one was generated |
| CPU ms/chunk | CPU time of the whole instance in that time, divided by the chunks |
| peak MiB | The largest resident memory of the instance |
| stop seconds | From `stop` until the process ended, which saves what no periodic save has |

The chunks around the square that decoration and light need are generated too, and count in the time but not in the chunks. Close other programs: the run does not detect a busy machine.

Each seed is one line of `target/bench-world-gen/<fallow commit>-<SDK commit>-<generator>-<size>x<size>-<threads>t.jsonl`. A run that was stopped goes on where it was: a seed in the file is not measured again, so delete the file to measure afresh.
