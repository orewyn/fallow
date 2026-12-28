#!/bin/sh
# Records the chunks in ../tests/recordings/chunks_*.txt from the vanilla server, which the tests compare
# fallow:world-gen with, block for block. Run it again after a change to the order in which
# chunks are decorated. It accepts the Minecraft EULA (https://aka.ms/MinecraftEULA) for the
# local, throwaway server that it starts. It needs Java 25 (`$JAVA_HOME`) and the jars that
# `cargo xtask extract-data` leaves in the SDK's checkout.
set -eu

reference=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$reference/../../.." && pwd)
java_bin=${JAVA_HOME:+$JAVA_HOME/bin/}
# data/ links to the SDK's checkout.
cache=$(cd "$root/data" && cd -P . && cd .. && pwd)/.cache
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

classpath="$cache/versions/26.4.1/server-26.4.1.jar:$(find "$cache/libraries" -name '*.jar' | paste -sd:)"
"${java_bin}javac" -cp "$classpath" -d "$work/classes" "$reference/ChunkRecorder.java"
printf 'Premain-Class: ChunkRecorder\n' > "$work/manifest"
"${java_bin}jar" cfm "$work/recorder.jar" "$work/manifest" -C "$work/classes" .

# record <name> <dimension> <seed> <first chunk x> <first chunk z> <side in chunks> [world preset]
record() {
    mkdir "$work/$1"
    cd "$work/$1"
    echo eula=true > eula.txt
    printf 'level-seed=%s\nonline-mode=false\nserver-port=25588\npause-when-empty-seconds=-1\nmax-tick-time=-1\n' \
        "$3" > server.properties
    printf 'level-type=%s\n' "${7:-minecraft:normal}" >> server.properties
    server() {
        "${java_bin}java" -Xmx4G -cp "$work/recorder.jar:$classpath" "-javaagent:$work/recorder.jar=$1" \
            net.minecraft.server.Main nogui > server.log 2>&1
    }
    # The first run makes the world and picks its spawn; its chunks were decorated in vanilla's
    # own order, so they are removed.
    server none
    find world -name '*.mca' -delete
    server "$reference/../tests/recordings/chunks_$1.txt,$2,$3,$4,$5,$6"
    grep -q 'CHUNKS RECORDED' server.log || { tail -40 server.log >&2; exit 1; }
    echo "recorded chunks_$1.txt"
}

record overworld overworld 4242 -2 -2 4
record forest overworld 12345 5 -3 2
record nether nether 4242 -1 -1 2
record end end 4242 80 -76 2
# The End's main island, with one of its obsidian pillars.
record end_island end 4242 1 -1 2
# The presets. A single biome world of a dedicated server is all plains.
record large_biomes overworld 4242 -1 -1 2 minecraft:large_biomes
record amplified overworld 4242 -1 -1 2 minecraft:amplified
record single_biome_surface overworld 4242 -1 -1 2 minecraft:single_biome_surface
