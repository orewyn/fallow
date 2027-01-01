#!/bin/sh
# Lets cargo reuse a target folder from the cache. Cargo compiles again what is
# newer than its last build, and a checkout makes every file new. So this gives
# each file that did not change the time it had, which the target folder holds in
# a list, and the others the time of now. The list travels in the cache with what
# was built, so a file that changed is newer than every build from before.
set -eu

# Cargo never deletes what no build needs any more. Past this size, in MB, the
# build starts from nothing. A limit near what a build from nothing takes, 15 to
# 23 GB here, would delete every build. The log says the size, and the room on the disk.
size=$(du -sm target 2>/dev/null | cut -f 1)
echo "the build from the cache is ${size:-0} MB"
df -h . | tail -n 1
if [ "${size:-0}" -gt 30000 ]; then
    echo "which is too large, so this build starts from nothing"
    rm -rf target
fi

list=target/file-times
now=$(date +%s)
mkdir -p target
touch "$list"

# A line is the time, the mode and hash of the file, and its path.
git -c core.quotePath=false ls-files --stage |
    awk -F '\t' -v now="$now" -v list="$list" '
        FILENAME == list { time[$2 FS $3] = $1; next }
        { print (($0 in time) ? time[$0] : now) FS $0 }
    ' "$list" - > "$list.new"
mv "$list.new" "$list"

cut -f 1 "$list" | sort -u | while read -r time; do
    awk -F '\t' -v time="$time" '$1 == time { print $3 }' "$list" |
        xargs -d '\n' touch --no-dereference --date="@$time"
done
echo "$(awk -F '\t' -v now="$now" '$1 == now' "$list" | wc -l) of $(wc -l < "$list") files are new to the build"
