#!/bin/sh
# Byte-identity harness (plan A2.3; rulings 0008 section 6 and 0000 O2).
#
# Runs the CPU corpus with `solve --all` at one and many workers on a base
# and a head executable, and reports three verdicts per case:
#   (a) text: stdout with the volatile lines removed, byte for byte, and the
#       exit status;
#   (b) semantic: the answer family and outcome (byte-identity/semantic.jq),
#       plus a bounded `--answers 2` run checked against the full family;
#   (c) receipts: `--stats --json` statistics by family
#       (byte-identity/receipt-families.tsv).
# It also repeats the base at many workers, text and receipts, to record
# whether output order or receipts vary between identical runs. Where they
# do, a many-worker difference is reported as `unstable`, not as a failure.
#
# The volatile lines are exactly those starting `Backend: ` (backend and
# worker count) and `Time: ` (wall times). No other normalization applies.
#
# Usage:
#   scripts/byte-identity.sh --base BIN --head BIN --out DIR
#     [--threads N] [--repeats R] [--time-limit SECONDS]
#     [--manifest FILE] [--corpus-root DIR]
#
# Build each executable in its own checkout and target directory. DIR must
# not exist. Exit status: 0 when every required verdict holds, 1 when one
# differs, 2 on a setup error. Recorded-only verdicts never fail the run.

set -u

usage() {
    sed -n '/^# Usage:/,/^# not exist/p' "$0" | sed 's/^# \{0,1\}//' >&2
    exit 2
}

fail_setup() {
    printf 'byte-identity: %s\n' "$1" >&2
    exit 2
}

repo_dir=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd) || exit 2
tooling=$repo_dir/scripts/byte-identity
base_bin=
head_bin=
out=
threads=$(getconf _NPROCESSORS_ONLN 2>/dev/null || printf '%s' 2)
repeats=3
time_limit=300
manifest=$repo_dir/validation/corpus/manifest.json
corpus_root=$repo_dir/validation/corpus/kr-domains

while [ $# -gt 0 ]; do
    case $1 in
        --base) base_bin=${2-}; shift 2 || usage ;;
        --head) head_bin=${2-}; shift 2 || usage ;;
        --out) out=${2-}; shift 2 || usage ;;
        --threads) threads=${2-}; shift 2 || usage ;;
        --repeats) repeats=${2-}; shift 2 || usage ;;
        --time-limit) time_limit=${2-}; shift 2 || usage ;;
        --manifest) manifest=${2-}; shift 2 || usage ;;
        --corpus-root) corpus_root=${2-}; shift 2 || usage ;;
        *) usage ;;
    esac
done

[ -n "$base_bin" ] && [ -n "$head_bin" ] && [ -n "$out" ] || usage
command -v jq >/dev/null 2>&1 || fail_setup 'jq is required'
for bin in "$base_bin" "$head_bin"; do
    case $bin in /*) ;; *) fail_setup "executable path must be absolute: $bin" ;; esac
    [ -x "$bin" ] || fail_setup "not executable: $bin"
done
for number in "$threads" "$repeats" "$time_limit"; do
    case $number in ''|*[!0-9]*) fail_setup "not a whole number: $number" ;; esac
done
[ "$threads" -gt 1 ] || fail_setup '--threads must exceed 1'
[ -r "$manifest" ] || fail_setup "manifest not readable: $manifest"
[ -d "$corpus_root" ] || fail_setup "corpus root not found: $corpus_root"
[ -e "$out" ] && fail_setup "output directory exists: $out"
mkdir -p -- "$out/raw" "$out/details" || fail_setup "cannot create $out"
out=$(CDPATH='' cd -- "$out" && pwd) || exit 2

sha256() {
    if command -v sha256sum >/dev/null 2>&1; then
        sha256sum -- "$1" | cut -d' ' -f1
    else
        shasum -a 256 -- "$1" | cut -d' ' -f1
    fi
}

{
    printf 'date\t%s\n' "$(date -u '+%Y-%m-%dT%H:%M:%SZ')"
    printf 'host\t%s\n' "$(uname -srm)"
    printf 'threads\t1 and %s\n' "$threads"
    printf 'repeats\t%s\n' "$repeats"
    printf 'time_limit_seconds\t%s\n' "$time_limit"
    printf 'manifest_sha256\t%s\n' "$(sha256 "$manifest")"
    printf 'tooling_sha256\t%s\n' "$(cat "$0" "$tooling/semantic.jq" "$tooling/receipts.jq" \
        "$tooling/receipt-families.tsv" | { if command -v sha256sum >/dev/null 2>&1; \
        then sha256sum; else shasum -a 256; fi; } | cut -d' ' -f1)"
    for side in base head; do
        if [ "$side" = base ]; then bin=$base_bin; else bin=$head_bin; fi
        printf '%s_executable\t%s\n' "$side" "$bin"
        printf '%s_sha256\t%s\n' "$side" "$(sha256 "$bin")"
        printf '%s_version\t%s\n' "$side" "$("$bin" --version 2>&1 | sed -n '1p')"
    done
} > "$out/identities.tsv"

jq -r '.cases[].path' "$manifest" > "$out/cases.txt" || fail_setup 'cannot read the case list'

# solve BIN CASE DEST ARGUMENTS... : run one solve from the corpus root and
# record stdout in DEST, stderr in DEST.err and the exit status in DEST.exit.
solve() {
    solve_bin=$1 solve_case=$2 solve_dest=$3
    shift 3
    (cd -- "$corpus_root" && "$solve_bin" solve "$solve_case" "$@" \
        --time-limit "${time_limit}s") > "$solve_dest" 2> "$solve_dest.err"
    printf '%s\n' "$?" > "$solve_dest.exit"
}

normalized() {
    grep -v -E '^(Backend|Time): ' -- "$1"
}

# classified FILE: the receipts of one JSON document as
# `class TAB exact-path TAB value`, `UNCLASSIFIED` for a field no row matches.
classified() {
    jq -r -f "$tooling/receipts.jq" -- "$1" | awk -F'\t' '
        FNR == NR {
            if ($0 !~ /^#/ && NF >= 2) { rules++; pattern[rules] = $1; family[rules] = $2 }
            next
        }
        {
            class = "UNCLASSIFIED"
            for (i = 1; i <= rules; i++) if ($1 ~ pattern[i]) { class = family[i]; break }
            print class "\t" $2 "\t" $3
        }' "$tooling/receipt-families.tsv" - | sort
}

family_of() {
    awk -F'\t' -v class="$2" '$1 == class { print $2 "\t" $3 }' "$1"
}

# same LABEL A B: print `same` or `differs`; keep a diff under details/.
same() {
    if cmp -s -- "$2" "$3"; then
        printf 'same'
    else
        diff -- "$2" "$3" > "$out/details/$1.diff" 2>&1
        printf 'differs'
    fi
}

# at_many VERDICT REPEATS: a many-worker comparison. When it differs and the
# base's own repeats also differ on this case, the base is not reproducible
# there, so the difference is `unstable`, not attributable to the head.
at_many() {
    if [ "$1" = differs ] && [ "$2" = differs ]; then
        printf 'unstable'
    else
        printf '%s' "$1"
    fi
}

# bounded_valid BOUNDED FULL: the bounded run's answers are distinct members
# of the full family, as many as two allows, with the same status.
bounded_valid() {
    if jq -e -n --slurpfile b "$1" --slurpfile f "$2" '
        ($b[0].answers) as $bounded | ($f[0].answers) as $full
        | ($bounded | length) == ([2, ($full | length)] | min)
          and ($bounded | unique | length) == ($bounded | length)
          and all($bounded[]; . as $answer | $full | index([$answer]) != null)
          and $b[0].outcome.status == $f[0].outcome.status' >/dev/null 2>&1; then
        printf 'valid'
    else
        printf 'invalid'
    fi
}

columns='case	text_t1	text_tN	text_t1_tN_base	text_t1_tN_head	text_repeats_base_tN	semantic_t1	semantic_tN	semantic_t1_tN_base	semantic_t1_tN_head	bounded_base	bounded_head	G_t1	G_tN	G_t1_tN_base	G_t1_tN_head	S_t1	S_tN	S_t1_tN_base	S_t1_tN_head	S_repeats_base_tN	M_t1	M_tN	M_repeats_base_tN	unclassified'
printf '%s\n' "$columns" > "$out/verdicts.tsv"

while IFS= read -r case_path; do
    id=$(printf '%s' "$case_path" | tr '/' '_')
    raw=$out/raw/$id
    mkdir -p -- "$raw"
    for side in base head; do
        if [ "$side" = base ]; then bin=$base_bin; else bin=$head_bin; fi
        for t in 1 "$threads"; do
            w=t$t
            [ "$t" = 1 ] || w=tN
            solve "$bin" "$case_path" "$raw/$side.$w.out" --all --threads "$t" --color never
            solve "$bin" "$case_path" "$raw/$side.$w.json" --all --threads "$t" --stats --json
            normalized "$raw/$side.$w.out" > "$raw/$side.$w.text"
            cat -- "$raw/$side.$w.out.exit" >> "$raw/$side.$w.text"
            jq -c -f "$tooling/semantic.jq" -- "$raw/$side.$w.json" > "$raw/$side.$w.semantic" 2>&1
            classified "$raw/$side.$w.json" > "$raw/$side.$w.receipts"
            for class in G S M; do
                family_of "$raw/$side.$w.receipts" "$class" > "$raw/$side.$w.$class"
            done
        done
        solve "$bin" "$case_path" "$raw/$side.bounded.json" --answers 2 --threads "$threads" --json
        jq -c -f "$tooling/semantic.jq" -- "$raw/$side.bounded.json" > "$raw/$side.bounded.semantic" 2>&1
    done
    text_repeats=same
    s_repeats=same
    m_repeats=same
    index=1
    while [ "$index" -le "$repeats" ]; do
        solve "$base_bin" "$case_path" "$raw/repeat.$index.out" --all --threads "$threads" --color never
        normalized "$raw/repeat.$index.out" > "$raw/repeat.$index.text"
        cat -- "$raw/repeat.$index.out.exit" >> "$raw/repeat.$index.text"
        [ "$(same "$id.text_repeat.$index" "$raw/base.tN.text" "$raw/repeat.$index.text")" = same ] \
            || text_repeats=differs
        solve "$base_bin" "$case_path" "$raw/repeat.$index.json" --all --threads "$threads" --stats --json
        classified "$raw/repeat.$index.json" > "$raw/repeat.$index.receipts"
        family_of "$raw/repeat.$index.receipts" S > "$raw/repeat.$index.S"
        family_of "$raw/repeat.$index.receipts" M > "$raw/repeat.$index.M"
        [ "$(same "$id.S_repeat.$index" "$raw/base.tN.S" "$raw/repeat.$index.S")" = same ] \
            || s_repeats=differs
        [ "$(same "$id.M_repeat.$index" "$raw/base.tN.M" "$raw/repeat.$index.M")" = same ] \
            || m_repeats=differs
        index=$((index + 1))
    done
    unclassified=$(cat -- "$raw"/*.receipts | grep -c '^UNCLASSIFIED' || true)
    {
        printf '%s' "$case_path"
        printf '\t%s' \
            "$(same "$id.text_t1" "$raw/base.t1.text" "$raw/head.t1.text")" \
            "$(at_many "$(same "$id.text_tN" "$raw/base.tN.text" "$raw/head.tN.text")" "$text_repeats")" \
            "$(same "$id.text_t1_tN_base" "$raw/base.t1.text" "$raw/base.tN.text")" \
            "$(same "$id.text_t1_tN_head" "$raw/head.t1.text" "$raw/head.tN.text")" \
            "$text_repeats" \
            "$(same "$id.semantic_t1" "$raw/base.t1.semantic" "$raw/head.t1.semantic")" \
            "$(same "$id.semantic_tN" "$raw/base.tN.semantic" "$raw/head.tN.semantic")" \
            "$(same "$id.semantic_t1_tN_base" "$raw/base.t1.semantic" "$raw/base.tN.semantic")" \
            "$(same "$id.semantic_t1_tN_head" "$raw/head.t1.semantic" "$raw/head.tN.semantic")" \
            "$(bounded_valid "$raw/base.bounded.semantic" "$raw/base.tN.semantic")" \
            "$(bounded_valid "$raw/head.bounded.semantic" "$raw/head.tN.semantic")" \
            "$(same "$id.G_t1" "$raw/base.t1.G" "$raw/head.t1.G")" \
            "$(same "$id.G_tN" "$raw/base.tN.G" "$raw/head.tN.G")" \
            "$(same "$id.G_t1_tN_base" "$raw/base.t1.G" "$raw/base.tN.G")" \
            "$(same "$id.G_t1_tN_head" "$raw/head.t1.G" "$raw/head.tN.G")" \
            "$(same "$id.S_t1" "$raw/base.t1.S" "$raw/head.t1.S")" \
            "$(at_many "$(same "$id.S_tN" "$raw/base.tN.S" "$raw/head.tN.S")" "$s_repeats")" \
            "$(same "$id.S_t1_tN_base" "$raw/base.t1.S" "$raw/base.tN.S")" \
            "$(same "$id.S_t1_tN_head" "$raw/head.t1.S" "$raw/head.tN.S")" \
            "$s_repeats" \
            "$(same "$id.M_t1" "$raw/base.t1.M" "$raw/head.t1.M")" \
            "$(at_many "$(same "$id.M_tN" "$raw/base.tN.M" "$raw/head.tN.M")" "$m_repeats")" \
            "$m_repeats" \
            "$unclassified"
        printf '\n'
    } >> "$out/verdicts.tsv"
done < "$out/cases.txt"

# Required verdicts fail the run on `differs` or `invalid`. `unstable` is
# counted and reported, never hidden: the base itself varies there (D12, D13).
# The rest are recorded for the owner (t1/tN order and search receipts;
# repeat stability). A case whose base varied only outside the repeats taken
# shows as `differs`; more repeats lower that chance.
required='text_t1 text_tN semantic_t1 semantic_tN semantic_t1_tN_base semantic_t1_tN_head bounded_base bounded_head G_t1 G_tN G_t1_tN_base G_t1_tN_head S_t1 S_tN M_t1 M_tN'
awk -F'\t' -v required="$required" '
    NR == 1 { for (i = 2; i <= NF; i++) name[i] = $i; columns = NF; next }
    {
        cases++
        for (i = 2; i < columns; i++) count[i, $i]++
        if ($columns != 0) unclassified_cases++
    }
    END {
        split(required, list, " ")
        for (r in list) need[list[r]] = 1
        status = 0
        printf "cases\t%d\n", cases
        for (i = 2; i < columns; i++) {
            line = name[i] "\t" (need[name[i]] ? "required" : "recorded")
            for (key in count) {
                split(key, part, SUBSEP)
                if (part[1] == i) line = line "\t" part[2] "=" count[key]
            }
            print line
            if (need[name[i]] && (count[i, "differs"] || count[i, "invalid"])) status = 1
        }
        printf "unclassified_cases\t%d\n", unclassified_cases
        if (unclassified_cases) status = 1
        printf "verdict\t%s\n", status ? "differs" : "identical"
        exit status
    }' "$out/verdicts.tsv" > "$out/summary.tsv"
status=$?
cat -- "$out/summary.tsv"
exit "$status"
