#!/bin/sh
# The coordinator's work rate near engagement: the calibration of the
# engagement threshold (docs/design/region-worker-engagement.md, M1, the
# rate; the observation record "The coordinator's work rate near
# engagement").
#
# Runs every case on one zetesis executable, a release build of the source
# being calibrated, as
#   solve PROGRAM [-c NAME=VALUE...] --all --backend cpu --threads W+1 \
#     --json --stats
# for each count W of region workers and each round, the rounds outermost
# and the worker counts innermost. The solve command keeps one thread for
# the coordinating caller, so W+1 threads run W workers. Each run leaves
# one receipt in walks.jsonl, the walk's record with its rate and whether
# it counts (scripts/engagement-rate/walk.jq states the selection rule);
# programs.tsv and summary.tsv give the statistic over programs
# (scripts/engagement-rate/statistic.jq). identities.tsv records the
# executable's SHA-256 and version, the source revision of the cases and
# whether the corpus there had local changes, the host, the parameters,
# and the load average at the start and the end; cases.tsv records each
# case with its program's SHA-256.
#
# Usage:
#   scripts/engagement-rate.sh --zetesis BIN --out DIR
#     [--workers "W..."] [--rounds R] [--cost-us C] [--time-limit SECONDS]
#     [--root DIR] [--batch NAME] [--case 'PATH [NAME=VALUE...]']...
#   scripts/engagement-rate.sh --summarize DIR [--cost-us C]
#
# --workers lists the region-worker counts (default "2 8 14"), each at
# least 2. --rounds is the runs per case and count (default 5). --cost-us
# is the engagement cost per worker in microseconds that a program's rate
# converts to a threshold (default 20). --time-limit bounds each run
# (default 300). --root is the checkout the cases are read from (default
# this script's). --batch names a batch of its corpus (default
# correctness). --case, repeatable, names a program by its path from the
# root, followed by the constants it is given, each NAME=VALUE passed as
# -c NAME=VALUE; the cases run without a batch unless --batch is given too.
# A case's receipts name it with its constants, so the same program with
# other constants is another program of the statistic. --summarize
# recomputes the statistic of an earlier run.
#
# Exit status: 0 when the statistic is written, 2 when the run cannot be
# set up or read. A run that fails, stops or walks no parallel region walk
# is a receipt that does not count, not a failure of this script.

usage() {
    sed -n '2,/^$/p' "$0" | sed 's/^# \{0,1\}//' >&2
    exit 2
}

fail() {
    printf 'engagement-rate: %s\n' "$1" >&2
    exit 2
}

repo_dir=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd) || exit 2
tooling=$repo_dir/scripts/engagement-rate
bin=
out=
workers='2 8 14'
rounds=5
cost=20
time_limit=300
root=$repo_dir
batch=correctness
batch_given=
cases=
summarize_only=

while [ $# -gt 0 ]; do
    case $1 in
        --zetesis) bin=${2-}; shift 2 || usage ;;
        --out) out=${2-}; shift 2 || usage ;;
        --workers) workers=${2-}; shift 2 || usage ;;
        --rounds) rounds=${2-}; shift 2 || usage ;;
        --cost-us) cost=${2-}; shift 2 || usage ;;
        --time-limit) time_limit=${2-}; shift 2 || usage ;;
        --root) root=${2-}; shift 2 || usage ;;
        --batch) batch=${2-}; batch_given=1; shift 2 || usage ;;
        --case) cases="$cases${2-}
"; shift 2 || usage ;;
        --summarize) summarize_only=${2-}; shift 2 || usage ;;
        *) usage ;;
    esac
done

command -v jq >/dev/null 2>&1 || fail 'jq is required'
for number in "$rounds" "$cost" "$time_limit"; do
    case $number in ''|*[!0-9]*) fail "not a whole number: $number" ;; esac
done
[ "$cost" -gt 0 ] || fail '--cost-us must be positive'

# The statistic of the receipts in $out/walks.jsonl.
summarize() {
    for view in programs summary; do
        jq -s -r --argjson cost "$cost" --arg view "$view" \
            -f "$tooling/statistic.jq" "$out/walks.jsonl" > "$out/$view.tsv" \
            || fail "cannot compute the $view statistic"
    done
}

if [ -n "$summarize_only" ]; then
    out=$summarize_only
    [ -r "$out/walks.jsonl" ] || fail "no receipts in $out"
    summarize
    cat -- "$out/summary.tsv"
    exit 0
fi

[ -n "$bin" ] && [ -n "$out" ] || usage
case $bin in /*) ;; *) fail "executable path must be absolute: $bin" ;; esac
[ -x "$bin" ] || fail "not executable: $bin"
[ "$rounds" -ge 1 ] || fail '--rounds must be at least 1'
[ -n "$workers" ] || fail '--workers lists no count'
for w in $workers; do
    case $w in ''|*[!0-9]*) fail "not a whole number: $w" ;; esac
    [ "$w" -ge 2 ] || fail "a parallel walk needs at least 2 workers: $w"
done
root=$(CDPATH='' cd -- "$root" && pwd) || fail "root not found: $root"
[ -e "$out" ] && fail "output directory exists: $out"
mkdir -p -- "$out" || fail "cannot create $out"
out=$(CDPATH='' cd -- "$out" && pwd) || exit 2

# The cases, one a line: a path from the root and the constants it is
# given. The batch's programs come first, then the named cases.
: > "$out/cases.txt"
if [ -z "$cases" ] || [ -n "$batch_given" ]; then
    batch_file=$root/corpus/batches/$batch.json
    [ -r "$batch_file" ] || fail "batch not readable: $batch_file"
    jq -r --slurpfile index "$root/corpus/index.json" '
        .ids[] as $id
        | [$index[0].entries[] | select(.id == $id)]
        | if length == 1 then .[0].program else error("no entry for \($id)") end
    ' "$batch_file" > "$out/cases.txt" || fail "cannot read the batch $batch"
fi
printf '%s' "$cases" >> "$out/cases.txt"
[ -s "$out/cases.txt" ] || fail 'no case selected'


# The SHA-256 of a file, as 64 lowercase hex digits.
sha256() {
    if command -v sha256sum >/dev/null 2>&1; then
        digest=$(sha256sum -- "$1") || return 1
    else
        digest=$(shasum -a 256 -- "$1") || return 1
    fi
    digest=${digest%% *}
    case $digest in *[!0-9a-f]*) return 1 ;; esac
    [ "${#digest}" -eq 64 ] || return 1
    printf '%s\n' "$digest"
}

# A case is split at blanks with globbing off: its first word is the
# program's path, each later word a constant.
while IFS= read -r case_line; do
    set -f
    set -- $case_line
    set +f
    [ $# -ge 1 ] || fail 'an empty case'
    program=$1
    shift
    for constant in "$@"; do
        case $constant in
            ?*=?*) ;;
            *) fail "not a constant NAME=VALUE: $constant" ;;
        esac
    done
    [ -r "$root/$program" ] || fail "case not readable: $program"
    digest=$(sha256 "$root/$program") || fail "cannot hash $program"
    printf '%s\t%s\n' "$case_line" "$digest"
done < "$out/cases.txt" > "$out/cases.tsv"

bin_digest=$(sha256 "$bin") || fail "cannot hash $bin"
# The cases' source revision, and the corpus files changed there, listed in
# corpus-changes.txt; `unknown` outside a git checkout.
revision=unknown
changes=unknown
if revision=$(git -C "$root" rev-parse HEAD 2>/dev/null); then
    if git -C "$root" status --porcelain -- corpus > "$out/corpus-changes.txt" 2>/dev/null; then
        changes=$(wc -l < "$out/corpus-changes.txt" | tr -d ' ')
    fi
else
    revision=unknown
fi
{
    printf 'executable\t%s\n' "$bin"
    printf 'executable_sha256\t%s\n' "$bin_digest"
    printf 'executable_version\t%s\n' "$("$bin" --version 2>&1 | sed -n '1p')"
    printf 'cases_root_revision\t%s\n' "$revision"
    printf 'corpus_local_changes\t%s\n' "$changes"
    printf 'host\t%s\n' "$(uname -srm)"
    printf 'host_model\t%s\n' "$(sysctl -n hw.model 2>/dev/null || printf unknown)"
    printf 'workers\t%s\n' "$workers"
    printf 'rounds\t%s\n' "$rounds"
    printf 'cost_us\t%s\n' "$cost"
    printf 'time_limit\t%s\n' "$time_limit"
    printf 'started\t%s\n' "$(date -u '+%Y-%m-%dT%H:%M:%SZ')"
    printf 'load_at_start\t%s\n' "$(uptime | sed 's/.*load averages*: //')"
} > "$out/identities.tsv"

: > "$out/walks.jsonl"
round=1
while [ "$round" -le "$rounds" ]; do
    while IFS= read -r case_line; do
        set -f
        set -- $case_line
        set +f
        program=$1
        shift
        # -c before each constant, the list rotated in place.
        count=$#
        while [ "$count" -gt 0 ]; do
            set -- "$@" -c "$1"
            shift
            count=$((count - 1))
        done
        for w in $workers; do
            threads=$((w + 1))
            "$bin" solve "$root/$program" "$@" --all --backend cpu \
                --threads "$threads" --json --stats --time-limit "$time_limit" \
                < /dev/null > "$out/run.json" 2> "$out/run.err"
            status=$?
            # jq reads an empty document as no input and writes nothing, so
            # a run that wrote none, such as one a signal ended, takes the
            # fallback receipt below.
            if ! [ -s "$out/run.json" ] ||
                ! jq -c --arg case "$case_line" --argjson workers "$w" \
                --argjson threads "$threads" --argjson round "$round" \
                --argjson exit "$status" -f "$tooling/walk.jq" "$out/run.json" \
                >> "$out/walks.jsonl" 2> /dev/null; then
                jq -nc --arg case "$case_line" --argjson workers "$w" \
                    --argjson threads "$threads" --argjson round "$round" \
                    --argjson exit "$status" '{case: $case, workers: $workers,
                    threads: $threads, round: $round, exit: $exit,
                    reason: "unread", counted: false}' >> "$out/walks.jsonl" \
                    || fail 'cannot write a receipt'
            fi
        done
    done < "$out/cases.txt"
    round=$((round + 1))
done
rm -f -- "$out/run.json" "$out/run.err"
{
    printf 'finished\t%s\n' "$(date -u '+%Y-%m-%dT%H:%M:%SZ')"
    printf 'load_at_end\t%s\n' "$(uptime | sed 's/.*load averages*: //')"
} >> "$out/identities.tsv"

summarize
cat -- "$out/summary.tsv"
