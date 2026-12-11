#!/bin/sh
# Byte-identity harness (plan A2.3; rulings 0008 section 6 and 0000 O2).
#
# Runs the CPU corpus with `solve --all` at one and many workers on a base
# and a head executable, and reports three verdicts per case:
#   (a) text: stdout with the volatile lines removed, byte for byte, and the
#       exit status. At many workers a difference only in the order of the
#       answer blocks is `order`, which ruling 0015's D12 admits;
#   (b) semantic: the answer family and outcome (byte-identity/semantic.jq),
#       plus bounded `--answers 2` runs at both worker counts checked against
#       the full family and the bounded-mode outcome;
#   (c) receipts: `--stats --json` statistics by family
#       (byte-identity/receipt-families.tsv).
# Every `--all` run must complete: exit 0, an exhausted outcome and no
# error. It also repeats the base at many workers, text and receipts. A
# receipt that varies between those repeats is a varying field; a head
# difference confined to varying fields is `unstable`, any other `differs`.
# Grounding receipts of every repeat must equal the one-worker run (O2).
#
# The volatile lines are exactly those starting `Backend: ` (backend and
# worker count) and `Time: ` (wall times). No other normalization applies.
# Before any run, each case's entry point and included files must match the
# manifest's SHA-256 digests.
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
case_count=$(wc -l < "$out/cases.txt" | tr -d ' ')
[ "$case_count" -gt 0 ] || fail_setup 'the manifest selects no cases'

# Every source a case reads must carry a digest in the manifest and match it.
jq -r '.cases[]
    | ([{path, sha256}] + [(.includes // [])[] | {path, sha256}]) as $digests
    | ($digests | map(.path)) as $known
    | ((.transitive_source_paths // [.path]) - $known) as $missing
    | if ($missing | length) > 0 then "MISSING\t\($missing[0])\t-"
      else $digests[] | "DIGEST\t\(.path)\t\(.sha256)" end' "$manifest" \
    > "$out/digests.tsv" || fail_setup 'cannot read the manifest digests'
while IFS="$(printf '\t')" read -r kind source_path digest; do
    [ "$kind" = DIGEST ] || fail_setup "no manifest digest for $source_path"
    [ -r "$corpus_root/$source_path" ] || fail_setup "source not readable: $source_path"
    [ "$(sha256 "$corpus_root/$source_path")" = "$digest" ] \
        || fail_setup "source differs from its manifest digest: $source_path"
done < "$out/digests.tsv"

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

# answer_order_free TEXT: the normalized text with answer numbers removed and
# the answer blocks sorted. A block is an `Answer: N` line, the next line (the
# shown atoms) and any `Optimization: ` lines after it, joined by tabs. Every
# other line keeps its order; `<answers>` marks where the first block stood,
# and the sorted blocks follow the other lines.
answer_order_free() {
    awk '
        function flush() { if (block != "") { print "B\t" block; block = "" } }
        /^Answer: [0-9]+$/ { flush(); block = "Answer:"; take = 1; if (!seen++) print "R\t<answers>"; next }
        take == 1 { block = block "\t" $0; take = 2; next }
        take == 2 && /^Optimization: / { block = block "\t" $0; next }
        { flush(); take = 0; print "R\t" $0 }
        END { flush() }' "$1" > "$1.tagged" || fail_setup "cannot read $1"
    grep '^R' -- "$1.tagged"
    grep '^B' -- "$1.tagged" | sort
}

# completed RAW SIDE: `complete` when, at both worker counts, the text and
# JSON `--all` runs exited 0 and the JSON reports an exhausted, error-free
# search; otherwise `incomplete`.
completed() {
    for w in t1 tN; do
        for exit_file in "$1/$2.$w.out.exit" "$1/$2.$w.json.exit"; do
            [ "$(cat -- "$exit_file")" = 0 ] || { printf 'incomplete'; return; }
        done
        jq -e '.outcome.completion == "exhausted" and .outcome.coverage == "exhausted"
            and .outcome.error == null
            and (.outcome.status == "satisfiable" or .outcome.status == "unsatisfiable")' \
            -- "$1/$2.$w.json" >/dev/null 2>&1 || { printf 'incomplete'; return; }
    done
    printf 'complete'
}

# A tool failure stops the run with status 2: an empty extraction must never
# pass for an empty set of receipts.
classified() {
    jq -r -f "$tooling/receipts.jq" -- "$1" > "$1.leaves" \
        || fail_setup "cannot extract receipts from $1"
    awk -F'\t' '
        FNR == NR {
            if ($0 !~ /^#/ && NF >= 2) { rules++; pattern[rules] = $1; family[rules] = $2 }
            next
        }
        {
            class = "UNCLASSIFIED"
            for (i = 1; i <= rules; i++) if ($1 ~ pattern[i]) { class = family[i]; break }
            print class "\t" $2 "\t" $3
        }
        END { if (rules == 0) exit 3 }' "$tooling/receipt-families.tsv" "$1.leaves" > "$1.classes" \
        || fail_setup "cannot classify receipts of $1"
    sort -- "$1.classes" || fail_setup "cannot sort receipts of $1"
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

# text_many LABEL BASE HEAD: a many-worker text comparison: `same`, `order`
# when only the order of the answer blocks differs, or `differs`.
text_many() {
    if cmp -s -- "$2" "$3"; then
        printf 'same'
        return
    fi
    diff -- "$2" "$3" > "$out/details/$1.diff" 2>&1
    answer_order_free "$2" > "$2.order-free"
    answer_order_free "$3" > "$3.order-free"
    if cmp -s -- "$2.order-free" "$3.order-free"; then
        printf 'order'
    else
        printf 'differs'
    fi
}

# varying_fields FILE...: over family files (`exact-path TAB value`), the
# paths whose value is not the same in every file, including paths some
# files lack.
varying_fields() {
    awk -F'\t' '
        FNR == 1 { files++ }
        {
            if (!($1 in value)) value[$1] = $2
            else if (value[$1] != $2) varied[$1] = 1
            present[$1]++
        }
        END { for (path in present) if (varied[path] || present[path] < files) print path }' "$@"
}

# receipts_many LABEL BASE HEAD VARYING: a many-worker receipt comparison:
# `same`; `unstable` when every differing field is in VARYING; else `differs`.
receipts_many() {
    if cmp -s -- "$2" "$3"; then
        printf 'same'
        return
    fi
    diff -- "$2" "$3" > "$out/details/$1.diff" 2>&1
    awk -F'\t' '
        FILENAME == ARGV[1] { varying[$1] = 1; next }
        FILENAME == ARGV[2] { base[$1] = $2; next }
        {
            if (!($1 in base) || base[$1] != $2) changed[$1] = 1
            seen[$1] = 1
        }
        END {
            for (path in base) if (!(path in seen)) changed[path] = 1
            verdict = "unstable"
            for (path in changed) if (!(path in varying)) verdict = "differs"
            printf "%s", verdict
        }' "$4" "$2" "$3"
}

# bounded_valid BOUNDED FULL EXIT_FILE: the bounded run exited 0 and its
# answers are distinct members of the full family; when it reports an
# exhausted search they are the whole family, and when it stopped at the
# requested models there are exactly two and the family has at least two.
bounded_valid() {
    [ "$(cat -- "$3")" = 0 ] || { printf 'invalid'; return; }
    if jq -e -n --slurpfile b "$1" --slurpfile f "$2" '
        ($b[0].answers) as $bounded | ($f[0].answers) as $full
        | $b[0].outcome as $outcome
        | ($bounded | unique | length) == ($bounded | length)
          and all($bounded[]; . as $answer | $full | index([$answer]) != null)
          and $outcome.status == $f[0].outcome.status
          and $outcome.published_models == ($bounded | length)
          and $outcome.error == null
          and (if $outcome.completion == "exhausted" then
                 $outcome.coverage == "exhausted" and $bounded == $full
               elif $outcome.completion == "requested_models" then
                 $outcome.coverage == "partial" and ($bounded | length) == 2
                 and ($full | length) >= 2
               else false end)' >/dev/null 2>&1; then
        printf 'valid'
    else
        printf 'invalid'
    fi
}

columns='case	complete_base	complete_head	text_t1	text_tN	text_t1_tN_base	text_t1_tN_head	text_repeats_base_tN	semantic_t1	semantic_tN	semantic_t1_tN_base	semantic_t1_tN_head	bounded_base_t1	bounded_base_tN	bounded_head_t1	bounded_head_tN	projection_evidence_t1	G_t1	G_tN	G_t1_tN_base	G_t1_tN_head	G_repeats_base_tN	S_t1	S_tN	S_t1_tN_base	S_t1_tN_head	S_repeats_base_tN	M_t1	M_tN	M_repeats_base_tN	unclassified'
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
            jq -c --arg part evidence -f "$tooling/semantic.jq" -- "$raw/$side.$w.json" \
                > "$raw/$side.$w.evidence" 2>&1
            classified "$raw/$side.$w.json" > "$raw/$side.$w.receipts"
            for class in G S M; do
                family_of "$raw/$side.$w.receipts" "$class" > "$raw/$side.$w.$class"
            done
            solve "$bin" "$case_path" "$raw/$side.$w.bounded.json" --answers 2 --threads "$t" --json
            jq -c -f "$tooling/semantic.jq" -- "$raw/$side.$w.bounded.json" \
                > "$raw/$side.$w.bounded.semantic" 2>&1
        done
    done
    text_repeats=same
    g_repeats=same
    index=1
    while [ "$index" -le "$repeats" ]; do
        solve "$base_bin" "$case_path" "$raw/repeat.$index.out" --all --threads "$threads" --color never
        normalized "$raw/repeat.$index.out" > "$raw/repeat.$index.text"
        cat -- "$raw/repeat.$index.out.exit" >> "$raw/repeat.$index.text"
        [ "$(same "$id.text_repeat.$index" "$raw/base.tN.text" "$raw/repeat.$index.text")" = same ] \
            || text_repeats=differs
        solve "$base_bin" "$case_path" "$raw/repeat.$index.json" --all --threads "$threads" --stats --json
        classified "$raw/repeat.$index.json" > "$raw/repeat.$index.receipts"
        for class in G S M; do
            family_of "$raw/repeat.$index.receipts" "$class" > "$raw/repeat.$index.$class"
        done
        [ "$(same "$id.G_repeat.$index" "$raw/base.t1.G" "$raw/repeat.$index.G")" = same ] \
            || g_repeats=differs
        index=$((index + 1))
    done
    for class in S M; do
        varying_fields "$raw/base.tN.$class" "$raw"/repeat.*."$class" > "$raw/varying.$class"
    done
    s_repeats=same
    [ -s "$raw/varying.S" ] && s_repeats=differs
    m_repeats=same
    [ -s "$raw/varying.M" ] && m_repeats=differs
    unclassified=$(cat -- "$raw"/*.receipts | grep -c '^UNCLASSIFIED' || true)
    {
        printf '%s' "$case_path"
        printf '\t%s' \
            "$(completed "$raw" base)" \
            "$(completed "$raw" head)" \
            "$(same "$id.text_t1" "$raw/base.t1.text" "$raw/head.t1.text")" \
            "$(text_many "$id.text_tN" "$raw/base.tN.text" "$raw/head.tN.text")" \
            "$(same "$id.text_t1_tN_base" "$raw/base.t1.text" "$raw/base.tN.text")" \
            "$(same "$id.text_t1_tN_head" "$raw/head.t1.text" "$raw/head.tN.text")" \
            "$text_repeats" \
            "$(same "$id.semantic_t1" "$raw/base.t1.semantic" "$raw/head.t1.semantic")" \
            "$(same "$id.semantic_tN" "$raw/base.tN.semantic" "$raw/head.tN.semantic")" \
            "$(same "$id.semantic_t1_tN_base" "$raw/base.t1.semantic" "$raw/base.tN.semantic")" \
            "$(same "$id.semantic_t1_tN_head" "$raw/head.t1.semantic" "$raw/head.tN.semantic")" \
            "$(bounded_valid "$raw/base.t1.bounded.semantic" "$raw/base.t1.semantic" "$raw/base.t1.bounded.json.exit")" \
            "$(bounded_valid "$raw/base.tN.bounded.semantic" "$raw/base.tN.semantic" "$raw/base.tN.bounded.json.exit")" \
            "$(bounded_valid "$raw/head.t1.bounded.semantic" "$raw/head.t1.semantic" "$raw/head.t1.bounded.json.exit")" \
            "$(bounded_valid "$raw/head.tN.bounded.semantic" "$raw/head.tN.semantic" "$raw/head.tN.bounded.json.exit")" \
            "$(same "$id.projection_evidence_t1" "$raw/base.t1.evidence" "$raw/head.t1.evidence")" \
            "$(same "$id.G_t1" "$raw/base.t1.G" "$raw/head.t1.G")" \
            "$(same "$id.G_tN" "$raw/base.tN.G" "$raw/head.tN.G")" \
            "$(same "$id.G_t1_tN_base" "$raw/base.t1.G" "$raw/base.tN.G")" \
            "$(same "$id.G_t1_tN_head" "$raw/head.t1.G" "$raw/head.tN.G")" \
            "$g_repeats" \
            "$(same "$id.S_t1" "$raw/base.t1.S" "$raw/head.t1.S")" \
            "$(receipts_many "$id.S_tN" "$raw/base.tN.S" "$raw/head.tN.S" "$raw/varying.S")" \
            "$(same "$id.S_t1_tN_base" "$raw/base.t1.S" "$raw/base.tN.S")" \
            "$(same "$id.S_t1_tN_head" "$raw/head.t1.S" "$raw/head.tN.S")" \
            "$s_repeats" \
            "$(same "$id.M_t1" "$raw/base.t1.M" "$raw/head.t1.M")" \
            "$(receipts_many "$id.M_tN" "$raw/base.tN.M" "$raw/head.tN.M" "$raw/varying.M")" \
            "$m_repeats" \
            "$unclassified"
        printf '\n'
    } >> "$out/verdicts.tsv"
done < "$out/cases.txt"

# Required verdicts fail the run on `differs`, `invalid` or an incomplete
# run. `order` and `unstable` are counted and reported, never hidden: D12
# admits answer order at many workers, and the base's own repeats vary in
# exactly those receipt fields. The rest are recorded for the owner (t1/tN
# order and search receipts; repeat stability; projection evidence). A field
# that varied only outside the repeats taken shows as `differs`; more
# repeats lower that chance.
required='complete_base complete_head text_t1 text_tN semantic_t1 semantic_tN semantic_t1_tN_base semantic_t1_tN_head bounded_base_t1 bounded_base_tN bounded_head_t1 bounded_head_tN G_t1 G_tN G_t1_tN_base G_t1_tN_head G_repeats_base_tN S_t1 S_tN M_t1 M_tN'
awk -F'\t' -v required="$required" -v expected="$case_count" '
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
            if (need[name[i]]) for (key in count) {
                split(key, part, SUBSEP)
                if (part[1] == i && part[2] ~ /^(differs|invalid|incomplete)$/) status = 1
            }
        }
        printf "unclassified_cases\t%d\n", unclassified_cases
        if (unclassified_cases) status = 1
        if (cases != expected || cases == 0) {
            printf "verdict_rows\t%d of %d cases\n", cases, expected
            status = 2
        }
        printf "verdict\t%s\n", (status == 2 ? "incomplete" : (status ? "differs" : "identical"))
        exit status
    }' "$out/verdicts.tsv" > "$out/summary.tsv"
status=$?
cat -- "$out/summary.tsv"
exit "$status"
