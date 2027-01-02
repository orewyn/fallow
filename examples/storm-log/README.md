# fallow-example-storm-log

Tells every player what brought each bolt of lightning down.

The plugin hears `orewyn:world/lightning-strike` after the bolt came down, so a strike that another plugin cancelled is not in the log. The test of the skeleton traps of [`fallow-mobs`](../../plugins/fallow-mobs) uses it to hear the strikes of a storm as another plugin does.
