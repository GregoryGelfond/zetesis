#!/bin/sh
# Self-test of scripts/byte-identity.sh on its fixtures (fixtures/).
#
# Usage: scripts/byte-identity/self-test.sh ZETESIS OUT
#
# ZETESIS is an absolute path to a zetesis executable; OUT must not exist.
# Each row below plants one defect through mutant.sh and states the exit
# status and the required verdict columns that must fail, and no others.
# Exit 0 when every row holds, 1 otherwise, 2 on a setup error.

set -u
[ $# -eq 2 ] || { sed -n '/^# Usage:/,/^# Exit/p' "$0" | sed 's/^# \{0,1\}//' >&2; exit 2; }
real=$1
out=$2
case $real in /*) ;; *) printf 'self-test: ZETESIS must be absolute\n' >&2; exit 2 ;; esac
[ -x "$real" ] || { printf 'self-test: not executable: %s\n' "$real" >&2; exit 2; }
[ -e "$out" ] && { printf 'self-test: output exists: %s\n' "$out" >&2; exit 2; }
here=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd) || exit 2
harness=$here/../byte-identity.sh
mutant=$here/mutant.sh
fixtures=$here/fixtures
mkdir -p -- "$out" || exit 2
failures=0

# check NAME EXPECTED_EXIT EXPECTED_FAILING BASE HEAD [CORPUS_ROOT]
check() {
    mkdir -p -- "$out/state-$1"
    MUTANT=$1 MUTANT_STATE=$out/state-$1 REAL_ZETESIS=$real \
        "$harness" --base "$4" --head "$5" --out "$out/$1" --threads 6 --repeats 3 \
        --manifest "$fixtures/manifest.json" --corpus-root "${6:-$fixtures/programs}" \
        > "$out/$1.summary" 2> "$out/$1.err"
    status=$?
    failing=$(awk -F'\t' '$2 == "required" && /(differs|invalid|incomplete)=/ { print $1 }' \
        "$out/$1.summary" | tr '\n' ' ' | sed 's/ $//')
    if [ "$status" = "$2" ] && [ "$failing" = "$3" ]; then
        printf 'ok\t%s\n' "$1"
    else
        printf 'FAIL\t%s\texit %s, expected %s\tfailing [%s], expected [%s]\n' \
            "$1" "$status" "$2" "$failing" "$3"
        failures=$((failures + 1))
    fi
}

check none 0 '' "$real" "$mutant"
check text 1 'text_t1 text_tN' "$real" "$mutant"
check semantic 1 'semantic_t1 semantic_tN bounded_head_t1 bounded_head_tN' "$real" "$mutant"
check grounding 1 'G_t1 G_tN' "$real" "$mutant"
check search 1 'S_t1' "$real" "$mutant"
check stableN 1 'S_tN' "$real" "$mutant"
check falseleaf 1 'S_t1' "$real" "$mutant"
check boundedlie 1 'bounded_head_t1 bounded_head_tN' "$real" "$mutant"
check bounded1 1 'bounded_head_t1' "$real" "$mutant"
check order 0 '' "$real" "$mutant"
check orderplus 1 'text_tN' "$real" "$mutant"
check failed 1 'complete_base complete_head bounded_base_t1 bounded_base_tN bounded_head_t1 bounded_head_tN' "$mutant" "$mutant"
check grepeat 1 'G_repeats_base_tN' "$mutant" "$real"
# An unclassified field fails through its own count, not a verdict column.
check field 1 '' "$real" "$mutant"
grep -q '^unclassified_cases	3$' "$out/field.summary" \
    || { printf 'FAIL\tfield\tunclassified_cases is not 3\n'; failures=$((failures + 1)); }

# A source that differs from its manifest digest stops the run before solving.
cp -R -- "$fixtures/programs" "$out/tampered"
printf '%% planted\n' >> "$out/tampered/three-free-atoms.lp"
check digest 2 '' "$real" "$real" "$out/tampered"

# An empty population is a setup error, not an identical comparison.
"$harness" --base "$real" --head "$real" --out "$out/empty" \
    --manifest "$fixtures/empty-manifest.json" --corpus-root "$fixtures/programs" \
    > /dev/null 2> "$out/empty.err"
[ $? = 2 ] && printf 'ok\tempty\n' || { printf 'FAIL\tempty\n'; failures=$((failures + 1)); }

# A tool failure stops the run: a receipt program that cannot load must not
# yield empty, equal receipts.
mkdir -p -- "$out/broken/scripts"
cp -R -- "$harness" "$here" "$out/broken/scripts/"
printf 'not a jq program (\n' > "$out/broken/scripts/byte-identity/receipts.jq"
"$out/broken/scripts/byte-identity.sh" --base "$real" --head "$real" --out "$out/tooling" \
    --repeats 1 --manifest "$fixtures/manifest.json" --corpus-root "$fixtures/programs" \
    > /dev/null 2> "$out/tooling.err"
[ $? = 2 ] && printf 'ok\ttooling\n' || { printf 'FAIL\ttooling\n'; failures=$((failures + 1)); }

[ "$failures" = 0 ]
