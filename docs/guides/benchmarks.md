# Benchmarks

## World generation

```sh
cargo xtask bench-world-gen
```

For each seed from 1 to 50 it starts a new release instance with `fallow:world-gen`, and has [`pregenerate`](https://github.com/orewyn/orewyn/blob/main/docs/guides/worlds.md#generate-a-world-ahead-of-its-players) make 32 by 32 chunks (1,024) of the overworld, with vanilla lighting, saved as Anvil. It builds the instance of the SDK commit in `Cargo.lock`, so instance and package match, or with `--orewyn <folder>` the instance of another orewyn checkout. It needs what the tests need, Java 25 or newer (`JAVA=<path>`) for the vanilla data, and Linux, because it reads `/proc`.

Options: `--seeds N`, `--first-seed N`, `--size CHUNKS` (the side of the square, even) `--generator ID`, `--generation-threads N` (`tick.generation-threads`; 0, the default, is one for each core), `--orewyn <folder>`, and for [the other servers](#against-other-servers) `--server`, `--parity`, `--java-workers N` and `--accept-eula`. A large square can run the generator out of memory ([#100](https://github.com/orewyn/fallow/issues/100)).

`--generator vanilla:overworld` measures the generator that orewyn held itself, on the same seeds, to compare with. orewyn removed it after 44d89e6, so this needs an SDK commit up to that one.

| Metric | What it is |
|---|---|
| chunks/s | Chunks of the square divided by the time from the command until the last one was generated |
| chunks/s with save | The same, with the time of `stop` added, which saves what is left. Compare servers with this one |
| CPU ms/chunk | CPU time of the whole instance in that time, divided by the chunks |
| peak MiB | The largest resident memory of the instance |
| stop seconds | From `stop` until the process ended, which saves what no periodic save has |

The chunks around the square that decoration and light need are generated too, and count in the time but not in the chunks. Close other programs: the run does not detect a busy machine.

Each seed is one line of `target/bench-world-gen/<fallow commit>-<orewyn commit>-<generator>-<threads>t-<size>x<size>.jsonl`. A run that was stopped goes on where it was: a seed in the file is not measured again, so delete the file to measure afresh.

### Against other servers

```sh
cargo xtask bench-world-gen --server fallow,paper,vanilla,pumpkin --parity --accept-eula --seeds 5 --size 64
```

`--server` takes `fallow` (the default), `vanilla`, `paper` and `pumpkin`, separated by commas. Vanilla and Paper, the Java servers, need `--accept-eula`, which accepts the [Minecraft EULA](https://aka.ms/MinecraftEULA), and `JAVA=<path>` if `java` on the `PATH` is older than 25. All generate the same square of the same seeds:

| Server | How it generates |
|---|---|
| `vanilla` | The server of the SDK's Minecraft version, with `forceload` |
| `paper` | The pinned Paper build with Chunky, with `--java-workers` chunk worker threads (default: one for each core) |
| `pumpkin` | [Pumpkin](https://github.com/Pumpkin-MC/Pumpkin) at a pinned commit, with `forceload`, its Nether and End off |

Jars are downloaded once into `target/bench-world-gen/jars` and checked against their SHA-256. Pumpkin is built from source once, with the stable Rust of `rustup`, which takes a while. A new Minecraft version needs a new Paper build in `xtask/src/bench_world_gen/jars.rs` and a new Pumpkin commit in `xtask/src/bench_world_gen/rival/pumpkin.rs`.

After the tables it prints how many times the chunks/s with save of each other server fallow makes. `--parity` also compares the saved worlds of each seed, and prints the share of cells with the same block, the same block state and the same biome.

The samples of the other servers are in `paper-<version>-<build>-<workers>w-<size>x<size>.jsonl`, `vanilla-<version>-<size>x<size>.jsonl` and `pumpkin-<commit>-<size>x<size>.jsonl`, beside fallow's. A later run takes them from there, so a new fallow commit is compared without timing them again. They hold for one machine: after you move to another one, delete the files.
