# ADR-0054. The plugin adds vanilla's advancements under their names

## Context

Orewyn awards advancements and lets a plugin add them under `minecraft:` while its own tree is off. It refuses one with a condition that it cannot check, and four of vanilla's have one. It also lets the advancement of a plugin win over that of a data pack.

## Decision

- `fallow:advancements` reads the tree from the extracted vanilla data and adds each file under vanilla's name.
- A name that a data pack gives is not added.
- One with a condition that cannot be checked is added with every criterion impossible, so it shows, keeps its children and is never earned, as in Orewyn's tree.

## Consequences

- Saved progress is kept, because names and criteria stay.
- A plugin does not see the filter of a data pack, so what a filter takes away is added.
