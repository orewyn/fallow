# ADR-0254. A mob that shoots in volleys does so from its mind

## Context

A blaze climbs over its target, shoots in volleys and is hurt by water. Orewyn flies the fireballs and slows its fall, but picks no target, does not lift it and does not hurt it in water.

## Decision

A volley is data of a hostile mob. Its mind times the shots and climbs by pushing its velocity, as it chooses the target. It is a hunter of the part, whose bite the instance keeps, and not a sentry. The plugin hurts it in water and rain over each batch, as it does a snow golem, because a mind sees no weather.

## Consequences

Another mob that shoots in volleys is one more table of numbers. A mind finds no path from the air, so such a mob comes nearer only from the ground.
