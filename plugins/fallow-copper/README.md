<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="Fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-copper

by Orewyn

The part `fallow-copper`: copper that ages as in vanilla, faster among older copper and not at all next to younger. A click on a copper golem statue changes its pose, and an axe wakes the golem of a statue that is neither weathered nor waxed. With the feature `library` it exports no plugin, so any plugin can link it: give `Copper::random_tick` the random ticks and `Copper::use_block` the clicks of the blocks that your manifest claims.

## Run the plugin

The plugin `fallow:copper` claims the random ticks of every copper block that still ages, and the clicks on every golem statue, so Orewyn's own rule does not run for them and nothing has to be turned off. It runs in every world.

## What Orewyn still does

Waxing, scraping and lightning cleaning copper stay with Orewyn: the plugin does not claim them yet, and lets honeycomb and an axe that wax or scrape a statue go on. Placing a statue stays with Orewyn. The chances are vanilla's; the random numbers are not.
