# ADR-0042. The plugin tells a mind the genes of its mob

## Context

A panda acts by two genes. orewyn draws none for a new panda, keeps no gene that a mind can ask for and tells a mind nothing of a baby's parents, but it shows the `MainGene` and `HiddenGene` of an entity's saved data.

## Decision

The plugin keeps the genes in vanilla's keys of the saved data. It draws them for a panda without them and takes a baby's from the two parents that it saw breed. Before the minds choose, it sets the variant that each panda's mind hears to the gene that shows.

## Consequences

A world that vanilla saved keeps its genes, and clients see them without a new look key. A baby whose parents the plugin did not see, after a restart between birth and first sight, draws its genes like any new panda.
