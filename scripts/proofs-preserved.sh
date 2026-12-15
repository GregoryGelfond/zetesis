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
scratch=$(mktemp -d)
trap 'rm -rf -- "$scratch"' 0
trap 'exit 130' INT
trap 'exit 143' TERM
git show "$1:proofs/theorems.json" > "$scratch/theorems.json"
git show "$1:proofs/axiom-audit.txt" > "$scratch/axiom-audit.txt"
scripts/maintenance.sh proof-preserved \
    --earlier-index "$scratch/theorems.json" \
    --earlier-audit "$scratch/axiom-audit.txt"
