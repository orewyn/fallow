#!/bin/sh
# Records the chunks in ../tests/recordings/chunks_*.txt from the vanilla server, which the tests compare
# fallow:world-gen with, block for block. Run it again after a change to the order in which
# chunks are decorated. It accepts the Minecraft EULA (https://aka.ms/MinecraftEULA) for the
# local, throwaway server that it starts. It needs Java 25 (`$JAVA_HOME`) and the jars that
# `cargo xtask extract-data` leaves in the SDK's checkout.
#
# `record-chunks.sh structures <seed> <folder>` records instead, into <folder>, the chunks
# around the nearest one of every structure of vanilla. Nothing of it is committed; compare
# fallow:world-gen with them with
#   FALLOW_RECORDINGS=<folder> cargo nextest run -p fallow-world-gen --features library \
#       --lib --run-ignored only recorded_structures
# It takes about half a minute for each structure.
#
# `record-chunks.sh area <dimension> <seed> <x> <z> <side> <folder>` records, the same way, the
# square of chunks of one dimension, for example one that `cargo xtask bench-world-gen --parity`
# says differs. Vanilla decorates it in the order of an instance, so what still differs is not
# the order. Read it with the test of `structures`, above.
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

server() {
    "${java_bin}java" -Xmx4G -cp "$work/recorder.jar:$classpath" "-javaagent:$work/recorder.jar=$1" \
        net.minecraft.server.Main nogui > server.log 2>&1
}

# record <output> <dimension> <seed> <first chunk x or structure> <first chunk z> <side in chunks>
# [world preset]
record() {
    preset=${7:-minecraft:normal}
    world=$work/seed$3-${preset#*:}
    # The first run of a seed makes the world and picks its spawn; its chunks were decorated
    # in vanilla's own order, so they are removed.
    if [ ! -d "$world" ]; then
        mkdir "$world"
        cd "$world"
        echo eula=true > eula.txt
        printf 'level-seed=%s\nonline-mode=false\nserver-port=25588\npause-when-empty-seconds=-1\nmax-tick-time=-1\n' \
            "$3" > server.properties
        printf 'level-type=%s\n' "$preset" >> server.properties
        server none
        find world -name '*.mca' -delete
    fi
    rm -rf "$work/run"
    cp -r "$world" "$work/run"
    cd "$work/run"
    server "$1,$2,$3,$4,$5,$6"
    if ! grep -q 'CHUNKS RECORDED' server.log; then
        tail -40 server.log >&2
        return 1
    fi
    echo "recorded $1"
}

if [ "${1:-}" = structures ]; then
    seed=$2
    mkdir -p "$3"
    out=$(cd "$3" && pwd)
    for file in "$cache"/../data/vanilla/26.4.1/data/minecraft/worldgen/structure/*.json; do
        structure=$(basename "$file" .json)
        case $structure in
            bastion_remnant | fortress | nether_fossil | ruined_portal_nether) dimension=nether ;;
            end_city) dimension=end ;;
            *) dimension=overworld ;;
        esac
        # A structure that the seed lacks is reported and passed over.
        record "$out/chunks_${dimension}_$structure.txt" "$dimension" "$seed" \
            "minecraft:$structure" 0 6 || echo "NOT recorded: $structure" >&2
    done
    exit
fi

if [ "${1:-}" = area ]; then
    mkdir -p "$7"
    out=$(cd "$7" && pwd)
    record "$out/chunks_$2_$3_$4_$5.txt" "$2" "$3" "$4" "$5" "$6"
    exit
fi

recorded=$reference/../tests/recordings
record "$recorded/chunks_overworld.txt" overworld 4242 -2 -2 4
record "$recorded/chunks_forest.txt" overworld 12345 5 -3 2
# Icebergs with a hollow cut out of them, beside an ocean.
record "$recorded/chunks_icebergs.txt" overworld 4242 -41 -25 2
# A lake that leaves cave air above the land, alone in its section.
record "$recorded/chunks_lake.txt" overworld 12345 -147 35 1
# An ancient city, where sculk veins grow beside sculk.
record "$recorded/chunks_sculk.txt" overworld -7788990011 71 81 1
record "$recorded/chunks_nether.txt" nether 4242 -1 -1 2
record "$recorded/chunks_end.txt" end 4242 80 -76 2
# The End's main island, with one of its obsidian pillars.
record "$recorded/chunks_end_island.txt" end 4242 1 -1 2
# The presets. A single biome world of a dedicated server is all plains.
for preset in large_biomes amplified single_biome_surface; do
    record "$recorded/chunks_$preset.txt" overworld 4242 -1 -1 2 "minecraft:$preset"
done
