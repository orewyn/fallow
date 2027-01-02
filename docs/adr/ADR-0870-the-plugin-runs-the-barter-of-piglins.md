# ADR-0870. The plugin runs the barter and the temper of piglins

## Context

A mind sees one mob, and not what a player wears or does. Piglins need both: they leave a player in gold armour alone, and take it amiss when a player takes gold. Their barter rolls a loot table and drops items, which a mind cannot do. Their spawn weapons fill the main hand, so a barter that takes the ingot into it would fail for the piglins that a vanilla world saved.

## Decision

The minds of piglins, brutes and hoglins walk and bite as those of the other monsters. Before they choose, the plugin takes the players in gold out of what a piglin sees, names who took gold as who hurt it, and adds the blocks that it runs from to what is near it. The barter removes the ingot from the click or the item on the ground, shows it in the off hand and drops what `minecraft:gameplay/piglin_bartering` gives.

## Consequences

No new call of Orewyn is needed, and a data pack changes the barter. The main hand of a piglin stays free for a weapon. The state of an admiring piglin is in the plugin's memory, so a restart or a reload loses the ingot.
