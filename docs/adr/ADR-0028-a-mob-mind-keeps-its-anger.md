# ADR-0028. A mob's mind keeps its anger, and a hurt one calls its kind through the batch

## Context

orewyn picks no target and keeps no anger for the mobs of a plugin. A mind sees one mob only,
and its peers carry neither who hurt them nor who owns them.

## Decision

Each mind that fights back keeps whom it is angry at and for how long, and names them in its
answer. Before the minds choose, `call_packs` reads the batch and tells each calm mob near a
hurt one who hit it, as if it had hit that mob. A tamed mob calls those whose owner stands
where its own does.

## Consequences

- Vanilla's numbers for anger and the call live in the part, and a plugin that links it can
  use them.
- The anger is in the plugin's memory: a restart, a reload or a trap calms every mob. A new
  mind tells orewyn to leave a target that an older one chose.
- A plugin that links the behaviours calls `call_packs` itself.
