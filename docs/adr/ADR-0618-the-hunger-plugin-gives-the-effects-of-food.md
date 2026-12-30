# ADR-0618. The hunger plugin gives the effects of food

Status: accepted

Replaces the part of [ADR-0009](ADR-0009-hunger-keeps-what-orewyn-does-not.md) that leaves the effects of food with Orewyn.

## Context

What food and drink do besides feeding belongs here. A plugin can claim an item in `[plugin.items]`, and Orewyn then gives it no effect and clears nothing.

## Decision

`fallow:hunger` claims each food with an effect, with vanilla's use time and need for hunger, and gives, takes or clears the effect when it hears `orewyn:player/consume-item`. The rules are in the library. Potions stay with Orewyn and are not claimed.

## Consequences

The effect comes one tick after the meal ends. The manifest repeats the use time of each claimed food, and a test compares it with the rules.
