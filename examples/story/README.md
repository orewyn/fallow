# example:story

A plugin of another author that keeps the first tab of vanilla's advancements and no other. It links [`fallow-advancements`](../../plugins/fallow-advancements) with the feature `library` and calls `add_vanilla` with the names that it wants:

```rust
fallow_advancements::add_vanilla(ctx, |name| name.starts_with("story/"))
```

Turn Orewyn's advancements off:

```toml
[plugins]
"vanilla:advancements" = false
```
