<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="Fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-copper

by Orewyn

The part `fallow-copper`: copper that ages, is waxed and scraped, and is cleaned by lightning, as in vanilla. It ages faster among older copper and not at all next to younger. Honeycomb waxes it, by hand or from a dispenser, and an axe takes off the wax or one stage. A click on a copper golem statue changes its pose, and an axe wakes the golem of a statue that is neither weathered nor waxed.

## Run the plugin

The plugin `fallow:copper` claims the random ticks, lightning strikes and dispensed items of the copper blocks, and the clicks on every golem statue, so Orewyn's own rule does not run for them and nothing has to be turned off. It hears honeycomb and axes through `orewyn:player/use-item-on-block`, after the block's own use. It runs in every world.

## Use the rules in your plugin

With the feature `library` the package exports no plugin, so any plugin can link it. Give `Copper` the calls of what your manifest claims and requests; [`orewyn.toml`](orewyn.toml) has the list.

```rust,ignore
use fallow_copper::Copper;
use orewyn::blocks::{ItemCost, Level};
use orewyn::prelude::*;

#[orewyn::plugin(id = "you:copper")]
#[derive(Default)]
struct Mine {
    copper: Copper,
}

#[orewyn::handlers(id = "you:copper")]
impl Mine {
    #[orewyn::on("orewyn:player/use-item-on-block")]
    fn tool(
        &mut self,
        ctx: &mut Ctx,
        event: &PlayerUseItemOnBlock,
    ) -> Decisions<PlayerUseItemOnBlock> {
        match self.copper.use_item_on_block(ctx, event) {
            Some(cost) => Decisions::new().take(cost),
            None => Decisions::new(),
        }
    }

    /// The blocks change here, in the tick after the click.
    #[orewyn::tick]
    fn act(&mut self, ctx: &mut Ctx) {
        self.copper.tick(ctx);
    }

    #[orewyn::lightning_struck]
    fn struck(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) -> bool {
        self.copper.lightning_struck(ctx, level, at)
    }
}
```

`Copper::random_tick` takes the random ticks, `Copper::use_block` the clicks on statues and `Copper::dispensed` the honeycomb of a dispenser.

## What Orewyn still does

Placing a statue stays with Orewyn. A player who waxes or scrapes by hand gets the sound and particles twice, from the client and from the plugin, as a plugin cannot leave a player out of them. The chances are vanilla's; the random numbers are not.
