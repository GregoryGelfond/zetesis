#!/bin/sh
# Refuse proof records that lose a theorem of an earlier commit's records.
# The rename map and the exception list are those of the working tree.
set -eu
if [ "$#" -ne 1 ]; then
    printf '%s\n' 'Usage: scripts/proofs-preserved.sh <earlier-commit>' >&2
    exit 2
fi
repo_dir=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
cd -- "$repo_dir"
# The argument is resolved once, to the commit that both files are read from.
# An empty revision before `:path` would name the staging index, and a branch
# could move between two reads.
earlier=$(git rev-parse --verify --quiet --end-of-options "$1^{commit}") || {
    printf "Not a commit: '%s'\n" "$1" >&2
    exit 2
}
scratch=$(mktemp -d)
trap 'rm -rf -- "$scratch"' 0
trap 'exit 130' INT
trap 'exit 143' TERM
# Each record must be a file that the comparison's reader admits by its
# length before a byte of it is written.
for name in theorems.json axiom-audit.txt; do
    record="$earlier:proofs/$name"
    if [ "$(git cat-file -t "$record")" != blob ]; then
        printf 'Not a file: proofs/%s in %s\n' "$name" "$earlier" >&2
        exit 1
    fi
    if ! scripts/maintenance.sh proof-file-admitted \
        "$(git cat-file -s "$record")"; then
        printf 'Not compared: proofs/%s in %s\n' "$name" "$earlier" >&2
        exit 1
    fi
    git cat-file blob "$record" > "$scratch/$name"
done
scripts/maintenance.sh proof-preserved \
    --earlier-index "$scratch/theorems.json" \
    --earlier-audit "$scratch/axiom-audit.txt"
