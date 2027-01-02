<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="Fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-archaeology

by Orewyn

The part `fallow-archaeology`: brushing suspicious sand and gravel, as in vanilla. A brush held on the block dusts it in steps while its item comes out. The tenth stroke drops the item, turns the block into sand or gravel and wears the brush by one. A block that is left alone settles back. The loot table of the block is rolled at the first stroke, which also counts for the `player_generates_container_loot` advancements.

## Run the plugin

The plugin `fallow:archaeology` claims the held use of suspicious sand and gravel, so nothing has to be turned off. Orewyn drops and breaks such a block when it falls.

## Use the rules in your plugin

With the feature `library` the package exports no plugin, so any plugin can link it. Give `Archaeology` the calls of what your manifest claims and requests; [`orewyn.toml`](orewyn.toml) has the list.

```rust,ignore
use fallow_archaeology::Archaeology;
use orewyn::blocks::{BlockUse, HeldUse, Level};
use orewyn::prelude::*;

#[orewyn::plugin(id = "you:archaeology")]
#[derive(Default)]
struct Mine {
    rules: Archaeology,
}

#[orewyn::handlers(id = "you:archaeology")]
impl Mine {
    #[orewyn::hold_use]
    fn hold(
        &mut self,
        _ctx: &mut Ctx,
        _level: &mut Level<'_>,
        _at: BlockPos,
        _used: BlockUse,
        item: &str,
    ) -> u32 {
        self.rules.hold(item)
    }

    #[orewyn::held_use]
    fn brushes(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        held: HeldUse,
        _item: &str,
    ) -> u32 {
        self.rules.held_use(ctx, level, at, held)
    }

    #[orewyn::tick]
    fn settle(&mut self, ctx: &mut Ctx) {
        self.rules.tick(ctx);
    }
}
```
