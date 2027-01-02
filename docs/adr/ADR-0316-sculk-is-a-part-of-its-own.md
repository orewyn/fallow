# ADR-0316. Sculk is a part of its own

## Context

A sculk sensor wakes to what moves or happens near it. Orewyn keeps the vibrations as a service that names no block, and Fallow owns every block that listens. The sensor belongs to no part that there is: redstone runs circuits, and a server can want sensors for a minigame without them.

## Decision

`fallow:sculk` is the part of sculk, and starts with the sensor. It claims the sensor's block entity tick, which finds each sensor that a player keeps active, also one that the world held before, and sets its listener there. The listener is taken away while the sensor is active or cooling down, and when its chunk leaves memory. What a sensor heard is kept until its next tick, which changes the block.

## Consequences

A plugin has at most 4,096 listeners, so no more sensors than that listen at once. The signal is the block's `power`; circuits read it when the redstone output of the sensor is built.
