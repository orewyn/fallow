# ADR-0016. The repository holds no Java programs and no vanilla dumps

Status: accepted

## Context

The repository becomes public. It held text dumps of values that Java programs read from vanilla's classes, tests that compared fallow only with those dumps, and comments that said code was copied from elsewhere or named Java classes and methods.

## Decision

- No `.java` files and no text dumps of values from vanilla's classes. The tests that only compared with a dump are removed. The JSON recordings under `tests/**/recordings`, which record what vanilla does as seen from outside, stay with their tests.
- Comments and documents say what the code does. "As vanilla does" is enough; they name no Java class or method and call nothing a copy or a port.
- Licence credit stays. The maths in `plugins/fallow-world-gen/src/math` still names fdlibm.

## Consequences

The repository holds less that comes from Mojang. A change to world generation is no longer compared value for value with vanilla: noise, random sources, density functions, biomes, carvers, features, surface rules, aquifers, structures, the `/locate` search and the spawn search lose that check. What stays are the fingerprints of generated chunks and the unit tests. A difference from vanilla is found by comparing against a running vanilla instance by hand.
