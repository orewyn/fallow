# Example: statistics from another plugin

A plugin that links the rules of [`fallow-statistics`](../../plugins/fallow-statistics) and not the plugin `fallow:statistics`: a parkour course that counts the jumps and distances of who runs it. `/course` starts a run; `/stat custom walk_one_cm` answers a statistic.

The call is in [`src/lib.rs`](src/lib.rs): `Counter::moved` in the handler of `orewyn:player/move`. The first move of a run says where it starts.

Test it with `cargo orewyn test` in this folder, after `cargo orewyn build --release` in the root.
