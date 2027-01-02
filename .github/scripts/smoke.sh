#!/bin/bash
# Starts a released Orewyn with the built packages, as someone who downloads both
# releases does, and fails unless every plugin starts and the server answers.
#
#   smoke.sh <folder of the Orewyn release> <packages> <Minecraft data>
#
# <packages> holds fallow.wasm. <Minecraft data> is a data/vanilla folder that
# `cargo xtask extract-data` of the same Orewyn wrote.
set -euo pipefail

orewyn=$(realpath "$1/orewyn")
packages=$(realpath "$2")
data=$(realpath "$3")
port=${SMOKE_PORT:-25599}

run=$(mktemp -d)
server=
trap '[ -z "$server" ] || kill "$server" 2>/dev/null || true; rm -rf "$run"' EXIT
mkdir "$run/plugins" "$run/data"
cp "$packages/fallow.wasm" "$run/plugins/"
ln -s "$data" "$run/data/vanilla"

# The config of the install steps in the README, with every part on.
cat > "$run/orewyn.toml" <<CONFIG
config-version = 3
bind = "127.0.0.1"
port = $port
online-mode = false

[worlds."orewyn:world"]
generator = "fallow:world-gen"
spawn = [0.5, 80.0, 0.5]

[plugins]
approve-all-permissions = true

[plugins."fallow:world-gen"]
raise-limits = true

[plugins."fallow:growth"]
raise-limits = true

[plugins."fallow:fire"]
raise-limits = true

[plugins."fallow:redstone"]
raise-limits = true

[plugins."fallow:crafting"]
raise-limits = true

[plugins."fallow:commands/command-blocks"]
raise-limits = true

[plugins."fallow:commands/place"]
raise-limits = true
CONFIG

cd "$run"
"$orewyn" > log 2>&1 &
server=$!

# A server list ping, as the multiplayer screen sends it: handshake, then status request.
ping() {
    local host=127.0.0.1 packet
    # Length, ID 0, protocol -1, host, port, next state 1; then an empty status request.
    packet=$(printf '\\x13\\x00\\xff\\xff\\xff\\xff\\x0f\\x09127.0.0.1\\x%02x\\x%02x\\x01\\x01\\x00' \
        $((port >> 8)) $((port & 255)))
    exec 3<> "/dev/tcp/$host/$port" || return 1
    printf '%b' "$packet" >&3
    timeout 5 head -c 64 <&3 | grep -qa '{'
    local status=$?
    exec 3>&-
    return "$status"
}

answered=
for _ in $(seq 300); do
    kill -0 "$server" 2>/dev/null || break
    if ping 2>/dev/null; then answered=1 && break; fi
    sleep 1
done
# Plugins run each tick: give them some before the log is read.
[ -z "$answered" ] || sleep 20
cat log
if [ -z "$answered" ] || ! kill -0 "$server" 2>/dev/null; then
    echo "::error::The released Orewyn does not run with these packages."
    exit 1
fi
if grep -q 'level=error' log; then
    echo "::error::The released Orewyn logged an error with these packages."
    exit 1
fi
echo "The released Orewyn runs with these packages."
