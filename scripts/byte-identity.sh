#!/bin/sh
# Byte-identity harness (plan A2.3; rulings 0008 section 6 and 0000 O2).
#
# Runs the CPU corpus with `solve --all` at one and many workers on a base
# and a head executable, and reports three verdicts per case:
#   (a) text: stdout with the volatile lines removed, byte for byte, and the
#       exit status. At many workers a difference only in the order of the
#       answer blocks is `order`, which ruling 0015's D12 admits;
#   (b) semantic: the answer family and outcome (byte-identity/semantic.jq),
#       plus bounded `--answers 2` runs at both worker counts: min(2, family
#       size) distinct members of the full family, with the full run's
#       optimum, costs and tie count (ruling 0015 Ruling 1);
#   (c) receipts: `--stats --json` statistics by family
#       (byte-identity/receipt-families.tsv).
# Every `--all` run must complete: exit 0, an exhausted outcome and no
# error. It also repeats the base at many workers, text and receipts; each
# repeat must complete too. A receipt that varies between those repeats is
# a varying field; a head difference confined to varying fields is
# `unstable`, any other `differs`. Grounding receipts of every repeat must
# equal the one-worker run (O2). Search and storage receipts are required
# equal at one worker only, and recorded at many (draft 0015 Ruling 5).
#
# The volatile lines are exactly those starting `Backend: ` (backend and
# worker count) and `Time: ` (wall times). No other normalization applies.
# The cases are the programs of a corpus batch (ruling 0018). Before any
# run, every file a case reads, found by following its `#include`
# directives, is sealed: its SHA-256 is recorded in digests.tsv.
# Under `#project`, answers are compared as classes over the domain read
# from `#project NAME/ARITY.` directives; another form is `unsupported`.
#
# Usage:
#   scripts/byte-identity.sh --base BIN --head BIN --out DIR
#     [--threads N] [--repeats R] [--time-limit SECONDS]
#     [--batch NAME | --manifest FILE] [--corpus-root DIR]
#   scripts/byte-identity.sh --summarize DIR
#
# --batch names a batch of the corpus at --corpus-root (default
# correctness). --manifest instead supplies the case list in the form the
# batch is read into, with the digests each file must have: {"cases":
# [{path, sha256, includes: [{path, sha256}]}]}, paths relative to the
# corpus root. The self-test uses it.
#
# --summarize recomputes the summary of an existing output directory from
# its verdicts.tsv and cases.txt, and exits as the full run would.
#
# Build each executable in its own checkout and target directory. DIR must
# not exist. --repeats must be at least 1. Exit status: 0 when every
# required verdict holds, 1 when one differs, 2 on a setup error or an
# incomplete verdict table. Recorded-only verdicts never fail the run.

set -u

usage() {
    sed -n '/^# Usage:/,/^# not exist/p' "$0" | sed 's/^# \{0,1\}//' >&2
    exit 2
}

# fail_setup MESSAGE: stop with status 2. Inside a command substitution
# the exit ends only the subshell, so the marker file lets the summary see
# the failure and refuse the run.
fail_setup() {
    printf 'byte-identity: %s\n' "$1" >&2
    [ -n "${out-}" ] && [ -d "$out" ] && printf '%s\n' "$1" >> "$out/setup-failures.txt"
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
batch=correctness
manifest=
corpus_root=$repo_dir/corpus

summarize() {
# Each required column names the verdicts that pass; any other value,
# empty cells included, fails the run. `order` and `unstable` pass and are
# counted, never hidden: D12 admits answer order at many workers, and the
# base's own repeats vary in exactly those receipt fields. The rest are
# recorded for the owner (t1/tN order and receipts; repeat stability;
# projection evidence; search and storage receipts at many workers, which
# draft 0015 Ruling 5 requires equal to the base at one worker only). A field that varied only
# outside the repeats taken shows as `differs`; more repeats lower that
# chance. A recorded column may hold only known verdicts. A cell outside
# them, a missing row or a tool failure inside a verdict (setup-failures.txt)
# makes the run `incomplete`, status 2.
required='complete_base=complete complete_head=complete complete_repeats=complete text_t1=same text_tN=same,order semantic_t1=same semantic_tN=same semantic_t1_tN_base=same semantic_t1_tN_head=same bounded_base_t1=valid bounded_base_tN=valid bounded_head_t1=valid bounded_head_tN=valid G_t1=same G_tN=same G_t1_tN_base=same G_t1_tN_head=same G_repeats_base_tN=same S_t1=same M_t1=same'
known='same,differs,order,unstable,valid,invalid,unsupported,complete,incomplete'
setup_failed=0
[ -s "$out/setup-failures.txt" ] && setup_failed=1
awk -F'\t' -v required="$required" -v known="$known" -v expected="$case_count" \
    -v setup_failed="$setup_failed" '
    NR == 1 { for (i = 2; i <= NF; i++) name[i] = $i; columns = NF; next }
    {
        cases++
        if (NF != columns) malformed++
        for (i = 2; i < columns; i++) count[i, $i]++
        if ($columns !~ /^[0-9]+$/) malformed++
        else if ($columns != 0) unclassified_cases++
    }
    END {
        split(known, list, ",")
        for (k in list) is_known[list[k]] = 1
        split(required, list, " ")
        for (r in list) {
            split(list[r], part, "=")
            need[part[1]] = 1
            split(part[2], ok, ",")
            for (o in ok) passes[part[1], ok[o]] = 1
        }
        status = 0
        printf "cases\t%d\n", cases
        for (i = 2; i < columns; i++) {
            line = name[i] "\t" (need[name[i]] ? "required" : "recorded")
            for (key in count) {
                split(key, part, SUBSEP)
                if (part[1] != i) continue
                line = line "\t" (part[2] == "" ? "<empty>" : part[2]) "=" count[key]
                if (!is_known[part[2]]) unknown++
                else if (need[name[i]] && !passes[name[i], part[2]] && status == 0) status = 1
            }
            print line
        }
        printf "unclassified_cases\t%d\n", unclassified_cases
        if (unclassified_cases && status == 0) status = 1
        if (unknown || malformed || setup_failed) {
            printf "unknown_cells\t%d\nmalformed_rows\t%d\nsetup_failures\t%d\n", unknown, malformed, setup_failed
            status = 2
        }
        if (cases != expected || cases == 0) {
            printf "verdict_rows\t%d of %d cases\n", cases, expected
            status = 2
        }
        printf "verdict\t%s\n", (status == 2 ? "incomplete" : (status ? "differs" : "identical"))
        exit status
    }' "$out/verdicts.tsv" > "$out/summary.tsv"
}

summarize_only=
while [ $# -gt 0 ]; do
    case $1 in
        --summarize) summarize_only=${2-}; shift 2 || usage ;;
        --base) base_bin=${2-}; shift 2 || usage ;;
        --head) head_bin=${2-}; shift 2 || usage ;;
        --out) out=${2-}; shift 2 || usage ;;
        --threads) threads=${2-}; shift 2 || usage ;;
        --repeats) repeats=${2-}; shift 2 || usage ;;
        --time-limit) time_limit=${2-}; shift 2 || usage ;;
        --batch) batch=${2-}; shift 2 || usage ;;
        --manifest) manifest=${2-}; shift 2 || usage ;;
        --corpus-root) corpus_root=${2-}; shift 2 || usage ;;
        *) usage ;;
    esac
done

if [ -n "$summarize_only" ]; then
    out=$summarize_only
    [ -r "$out/verdicts.tsv" ] && [ -r "$out/cases.txt" ] || fail_setup "no verdict table in $out"
    case_count=$(wc -l < "$out/cases.txt" | tr -d ' ')
    summarize
    status=$?
    cat -- "$out/summary.tsv"
    exit "$status"
fi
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
# The repeat-dependent checks need at least one repeat to mean anything.
[ "$repeats" -ge 1 ] || fail_setup '--repeats must be at least 1'
[ -d "$corpus_root" ] || fail_setup "corpus root not found: $corpus_root"
if [ -n "$manifest" ]; then
    [ -r "$manifest" ] || fail_setup "manifest not readable: $manifest"
else
    batch_file=$corpus_root/batches/$batch.json
    index_file=$corpus_root/index.json
    [ -r "$batch_file" ] || fail_setup "batch not readable: $batch_file"
    [ -r "$index_file" ] || fail_setup "corpus index not readable: $index_file"
fi
[ -e "$out" ] && fail_setup "output directory exists: $out"
mkdir -p -- "$out/raw" "$out/details" || fail_setup "cannot create $out"
out=$(CDPATH='' cd -- "$out" && pwd) || exit 2

# The batch's programs, as paths relative to the corpus root; their files
# are sealed as they are read. An id the index does not hold stops the run.
seal_on_read=
if [ -z "$manifest" ]; then
    seal_on_read=1
    manifest=$out/manifest.json
    jq --slurpfile index "$index_file" '
        def local: sub("^corpus/"; "");
        {cases: [.ids[] as $id
            | ([$index[0].entries[] | select(.id == $id)]
               | if length == 1 then .[0] else error("no entry for \($id)") end)
            | {path: (.program | local)}]}
    ' "$batch_file" > "$manifest" || fail_setup "cannot read the batch $batch"
fi

# The SHA-256 of a file, as 64 lowercase hex digits; a status other than 0
# when the file cannot be hashed, so that no empty digest is ever recorded.
sha256() {
    if command -v sha256sum >/dev/null 2>&1; then
        digest=$(sha256sum -- "$1") || return 1
    else
        digest=$(shasum -a 256 -- "$1") || return 1
    fi
    digest=${digest%% *}
    case $digest in
        *[!0-9a-f]*) return 1 ;;
    esac
    [ "${#digest}" -eq 64 ] || return 1
    printf '%s\n' "$digest"
}

jq -r '.cases[].path' "$manifest" > "$out/cases.txt" || fail_setup 'cannot read the case list'
case_count=$(wc -l < "$out/cases.txt" | tr -d ' ')
[ "$case_count" -gt 0 ] || fail_setup 'the batch selects no cases'
# A case's artifacts live under its path with `/` written as `_`; two cases
# that map to one name would overwrite each other.
duplicate=$(tr '/' '_' < "$out/cases.txt" | sort | uniq -d | sed -n '1p')
[ -z "$duplicate" ] || fail_setup "two cases share the artifact name $duplicate"
corpus_real=$(CDPATH='' cd -- "$corpus_root" && pwd -P) || fail_setup "cannot resolve $corpus_root"

# includes_of FILE: the `#include "PATH".` targets of one corpus file,
# relative to the corpus root. Includes resolve against the including
# file's directory. A `<...>` include, or a target outside the corpus root,
# stops the run: its bytes could not be checked.
includes_of() {
    includes_dir=$(dirname -- "$1")
    # The file's code, as clingo's lexer reads it: line comments, block
    # comments (%* ... *%) and nothing inside a string end a directive's
    # search; lines are joined, so a directive may span them. A directive
    # in any other form is UNSUPPORTED and stops the run, so no include
    # clingo reads goes unsealed.
    awk '
        {
            n = length($0)
            for (k = 1; k <= n; k++) {
                c = substr($0, k, 1)
                if (state == "block") {
                    if (c == "*" && substr($0, k + 1, 1) == "%") { state = ""; k++ }
                    continue
                }
                if (state == "string") {
                    code = code c
                    if (c == "\\") { code = code substr($0, k + 1, 1); k++ }
                    else if (c == "\"") state = ""
                    continue
                }
                if (c == "%") {
                    if (substr($0, k + 1, 1) == "*") { state = "block"; k++; continue }
                    break
                }
                if (c == "\"") state = "string"
                code = code c
            }
            if (state == "string") state = ""
            code = code " "
        }
        END {
            while (match(code, /#include[ \t]*/)) {
                rest = substr(code, RSTART + RLENGTH)
                if (substr(rest, 1, 1) == "<") { print "SYSTEM"; code = rest; continue }
                if (!match(rest, /^"[^"]*"/)) { print "UNSUPPORTED"; code = rest; continue }
                found = substr(rest, 2, RLENGTH - 2)
                print "FILE\t" found
                code = substr(rest, RLENGTH + 1)
            }
        }' "$corpus_root/$1" > "$out/includes.tmp" || fail_setup "cannot read $1"
    while IFS="$(printf '\t')" read -r include_kind include_path; do
        [ "$include_kind" != UNSUPPORTED ] || fail_setup "an #include form this scan cannot read in $1"
        [ "$include_kind" = FILE ] || fail_setup "system include in $1"
        target_dir=$(CDPATH='' cd -- "$corpus_root/$includes_dir/$(dirname -- "$include_path")" \
            2>/dev/null && pwd -P) || fail_setup "include not found in $1: $include_path"
        case $target_dir/ in
            "$corpus_real"/*) ;;
            *) fail_setup "include outside the corpus root in $1: $include_path" ;;
        esac
        target=${target_dir#"$corpus_real"}/$(basename -- "$include_path")
        printf '%s\n' "${target#/}"
    done < "$out/includes.tmp"
}

# source_closure CASE: every file CASE reads, itself first, then the
# includes in the order found, each once.
source_closure() {
    printf '%s\n' "$1" > "$out/closure.tmp"
    closure_done=0
    while [ "$closure_done" -lt "$(wc -l < "$out/closure.tmp")" ]; do
        closure_done=$((closure_done + 1))
        includes_of "$(sed -n "${closure_done}p" "$out/closure.tmp")" > "$out/found.tmp"
        while IFS= read -r found; do
            grep -qxF -- "$found" "$out/closure.tmp" || printf '%s\n' "$found" >> "$out/closure.tmp"
        done < "$out/found.tmp"
    done
    cat -- "$out/closure.tmp"
}

# Batch mode seals as it reads: each case's files and their digests become
# a manifest of the form `--manifest` takes, so that the run can be
# replayed, and the run below verifies against it as in manifest mode.
if [ -n "$seal_on_read" ]; then
    : > "$out/sealed.tsv"
    while IFS= read -r case_path; do
        source_closure "$case_path" > "$out/sealed.closure"
        while IFS= read -r source_path; do
            [ -r "$corpus_root/$source_path" ] || fail_setup "source not readable: $source_path"
            digest=$(sha256 "$corpus_root/$source_path") \
                || fail_setup "cannot hash $source_path"
            printf '%s\t%s\t%s\n' "$case_path" "$source_path" "$digest" >> "$out/sealed.tsv"
        done < "$out/sealed.closure"
    done < "$out/cases.txt"
    # A case's closure lists the case first, then its includes.
    jq -R -s '
        [split("\n")[] | select(length > 0) | split("\t")
         | {case: .[0], path: .[1], sha256: .[2]}]
        | group_by(.case) as $groups
        | {cases: [$cases[] as $case
            | ($groups[] | select(.[0].case == $case)) as $files
            | {path: $case, sha256: $files[0].sha256,
               includes: [$files[1:][] | {path, sha256}]}]}
    ' --argjson cases "$(jq -R -s 'split("\n") | map(select(length > 0))' "$out/cases.txt")" \
        "$out/sealed.tsv" > "$out/manifest.sealed.json" \
        || fail_setup 'cannot write the sealed manifest'
    mv -- "$out/manifest.sealed.json" "$manifest" || fail_setup 'cannot write the sealed manifest'
fi

# Hashed here, in this shell, so that a failure stops the run.
if [ -n "${batch_file-}" ]; then
    batch_digest=$(sha256 "$batch_file") || fail_setup "cannot hash $batch_file"
    index_digest=$(sha256 "$index_file") || fail_setup "cannot hash $index_file"
fi
manifest_digest=$(sha256 "$manifest") || fail_setup "cannot hash $manifest"
base_digest=$(sha256 "$base_bin") || fail_setup "cannot hash $base_bin"
head_digest=$(sha256 "$head_bin") || fail_setup "cannot hash $head_bin"
{
    printf 'date\t%s\n' "$(date -u '+%Y-%m-%dT%H:%M:%SZ')"
    printf 'host\t%s\n' "$(uname -srm)"
    printf 'threads\t1 and %s\n' "$threads"
    printf 'repeats\t%s\n' "$repeats"
    printf 'time_limit_seconds\t%s\n' "$time_limit"
    if [ -n "${batch_file-}" ]; then
        printf 'batch\t%s\n' "$batch"
        printf 'batch_sha256\t%s\n' "$batch_digest"
        printf 'index_sha256\t%s\n' "$index_digest"
    fi
    printf 'manifest_sha256\t%s\n' "$manifest_digest"
    printf 'tooling_sha256\t%s\n' "$(cat "$0" "$tooling/semantic.jq" "$tooling/receipts.jq" \
        "$tooling/receipt-families.tsv" | { if command -v sha256sum >/dev/null 2>&1; \
        then sha256sum; else shasum -a 256; fi; } | cut -d' ' -f1)"
    for side in base head; do
        if [ "$side" = base ]; then
            bin=$base_bin digest=$base_digest
        else
            bin=$head_bin digest=$head_digest
        fi
        printf '%s_executable\t%s\n' "$side" "$bin"
        printf '%s_sha256\t%s\n' "$side" "$digest"
        printf '%s_version\t%s\n' "$side" "$("$bin" --version 2>&1 | sed -n '1p')"
    done
} > "$out/identities.tsv"

# Every source a case reads, found by following its includes, must carry a
# digest in the manifest and match it. The manifest's own include lists are
# not trusted to be complete.
#
# The projection domain of a case is read from the same sources: the
# `#project NAME/ARITY.` directives, as JSON for semantic.jq. Any other
# `#project` form is recorded as `unsupported`, and its cases fail.
mkdir -p -- "$out/sources" || fail_setup "cannot create $out/sources"
: > "$out/digests.tsv"
case_index=0
while IFS= read -r case_path; do
    id=$(printf '%s' "$case_path" | tr '/' '_')
    source_closure "$case_path" | sort > "$out/sources/$id.closure"
    jq -r --argjson i "$case_index" '.cases[$i]
        | ([{path, sha256}] + [(.includes // [])[] | {path, sha256}])[]
        | "\(.path)\t\(.sha256)"' "$manifest" | sort -u > "$out/sources/$id.digests" \
        || fail_setup "cannot read the manifest digests of $case_path"
    cut -f1 "$out/sources/$id.digests" | sort -u > "$out/sources/$id.listed"
    missing=$(comm -23 "$out/sources/$id.closure" "$out/sources/$id.listed" | sed -n '1p')
    [ -z "$missing" ] || fail_setup "no manifest digest for $missing, read by $case_path"
    while IFS="$(printf '\t')" read -r source_path digest; do
        grep -qxF -- "$source_path" "$out/sources/$id.closure" \
            || fail_setup "manifest lists $source_path, which $case_path does not read"
        [ -r "$corpus_root/$source_path" ] || fail_setup "source not readable: $source_path"
        actual=$(sha256 "$corpus_root/$source_path") \
            || fail_setup "cannot hash $source_path"
        [ "$actual" = "$digest" ] \
            || fail_setup "source differs from its manifest digest: $source_path"
        printf '%s\t%s\t%s\n' "$case_path" "$source_path" "$digest" >> "$out/digests.tsv"
    done < "$out/sources/$id.digests"
    while IFS= read -r source_path; do
        awk '{ sub(/%.*/, "") } /#project/' "$corpus_root/$source_path"
    done < "$out/sources/$id.closure" | awk '
        BEGIN { printf "[" }
        {
            line = $0
            if (line !~ /^[ \t]*#project[ \t]+-?[a-z_][A-Za-z0-9_]*\/[0-9]+[ \t]*\.[ \t]*$/) {
                unsupported = 1; next
            }
            sub(/^[ \t]*#project[ \t]+/, "", line)
            sub(/[ \t]*\.[ \t]*$/, "", line)
            sign = "positive"
            if (line ~ /^-/) { sign = "negative"; line = substr(line, 2) }
            split(line, part, "/")
            printf "%s{\"predicate\":\"%s\",\"arity\":%d,\"sign\":\"%s\"}", (n++ ? "," : ""), part[1], part[2], sign
        }
        END { printf "]\n"; if (unsupported) print "UNSUPPORTED" }' > "$out/sources/$id.domain" \
        || fail_setup "cannot read the projection domain of $case_path"
    case_index=$((case_index + 1))
done < "$out/cases.txt"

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

# answer_order_free TEXT: the normalized text with the order of answer
# blocks removed and nothing else. A block is an `Answer: N` line, the next
# line (the shown atoms) and any `Optimization: ` lines after it, joined by
# tabs. A run of consecutive blocks is a section; blocks are sorted within
# their section, and every other line keeps its place relative to the
# sections. Answer numbers must run 1, 2, 3 ... through the whole text: a
# repeated, skipped or out-of-order number adds a line that marks it, so a
# numbering change is never taken for an order change.
answer_order_free() {
    awk '
        function flush() { if (block != "") { printf "%09d\tB\t%s\n", section, block; block = "" } }
        /^Answer: [0-9]+$/ {
            flush()
            if (!in_section) { position++; section = position; in_section = 1 }
            number = substr($0, 9) + 0
            if (number != ++expected) printf "%09d\tR\tbad answer number %d, expected %d\n", ++position, number, expected
            block = "Answer:"; take = 1; next
        }
        take == 1 { block = block "\t" $0; take = 2; next }
        take == 2 && /^Optimization: / { block = block "\t" $0; next }
        { flush(); take = 0; in_section = 0; printf "%09d\tR\t%s\n", ++position, $0 }
        END { flush() }' "$1" > "$1.tagged" || fail_setup "cannot read $1"
    LC_ALL=C sort -t "$(printf '\t')" -k1,1 -k3 -- "$1.tagged" || fail_setup "cannot sort $1"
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

# bounded_valid BOUNDED FULL EXIT_FILE: a bounded (`--answers 2`) run
# against the complete run of the same binary and worker count. `valid`
# when the run exited 0 without error, interruption or publication stop;
# its answers are distinct members of the full family and number
# min(2, family size), as published; its status is the full run's; and its
# coverage matches its completion: `exhausted` with an exhausted search, or
# `requested_models` with a partial one and a family of at least two.
# Delivery and optimality are separate: a proved optimum need not deliver
# every tie, so under optimization the run must instead report the full
# run's optimality, optimal costs and tie count. Without optimization an
# exhausted run delivers the whole family. `unsupported` when either side
# is an unsupported projection.
bounded_valid() {
    [ "$(cat -- "$3")" = 0 ] || { printf 'invalid'; return; }
    if jq -e '.unsupported == true' -- "$1" >/dev/null 2>&1 \
        || jq -e '.unsupported == true' -- "$2" >/dev/null 2>&1; then
        printf 'unsupported'
        return
    fi
    if jq -e -n --slurpfile b "$1" --slurpfile f "$2" '
        ($b[0].answers) as $bounded | ($f[0].answers) as $full
        | $b[0].outcome as $outcome | $f[0].outcome as $complete
        | ([2, ($full | length)] | min) as $deliverable
        | ($bounded | unique | length) == ($bounded | length)
          and all($bounded[]; . as $answer | $full | index([$answer]) != null)
          and ($bounded | length) == $deliverable
          and $outcome.published_models == ($bounded | length)
          and $outcome.status == $complete.status
          and $outcome.error == null
          and $outcome.interruption == null
          and $outcome.publication_stop == null
          and (if $complete.optimization == null then $outcome.optimization == null
               else $outcome.optimization == $complete.optimization end)
          and (if $outcome.completion == "exhausted" then
                 $outcome.coverage == "exhausted"
                 and ($complete.optimization != null or $bounded == $full)
               elif $outcome.completion == "requested_models" then
                 $outcome.coverage == "partial" and ($full | length) >= 2
               else false end)' >/dev/null 2>&1; then
        printf 'valid'
    else
        printf 'invalid'
    fi
}

# receipts_many_sampled ...: receipts_many when every repeat completed;
# otherwise `incomplete`, since the base's own variation was not sampled.
receipts_many_sampled() {
    if [ "$repeats_complete" = complete ]; then
        receipts_many "$@"
    else
        printf 'incomplete'
    fi
}

# semantic_same LABEL A B: `same` or `differs` over two semantic files, or
# `unsupported` when either is an unsupported projection.
semantic_same() {
    if jq -e '.unsupported == true' -- "$2" >/dev/null 2>&1 \
        || jq -e '.unsupported == true' -- "$3" >/dev/null 2>&1; then
        printf 'unsupported'
        return
    fi
    same "$@"
}

# extract IN OUT FILTER-ARGUMENTS...: run jq on IN into OUT, diagnostics in
# OUT.err; a jq failure is a tooling failure and stops the run.
extract() {
    extract_in=$1 extract_out=$2
    shift 2
    jq -c "$@" -- "$extract_in" > "$extract_out" 2> "$extract_out.err" \
        || fail_setup "jq failed on $extract_in (see $extract_out.err)"
}

# semantic_of JSON OUT [PART]: the semantic or evidence view of one run,
# with the case's projection domain.
semantic_of() {
    extract "$1" "$2" -f "$tooling/semantic.jq" --arg part "${3:-semantic}" \
        --argjson domain "$domain" --argjson unsupported "$unsupported"
}

# repeat_complete RAW INDEX: the repeat's text and JSON runs exited 0 and the
# JSON reports an exhausted, error-free search.
repeat_complete() {
    [ "$(cat -- "$1/repeat.$2.out.exit")" = 0 ] && [ "$(cat -- "$1/repeat.$2.json.exit")" = 0 ] \
        && jq -e '.outcome.completion == "exhausted" and .outcome.coverage == "exhausted"
            and .outcome.error == null' -- "$1/repeat.$2.json" >/dev/null 2>&1
}

columns='case	complete_base	complete_head	complete_repeats	text_t1	text_tN	text_t1_tN_base	text_t1_tN_head	text_repeats_base_tN	semantic_t1	semantic_tN	semantic_t1_tN_base	semantic_t1_tN_head	bounded_base_t1	bounded_base_tN	bounded_head_t1	bounded_head_tN	projection_evidence_t1	G_t1	G_tN	G_t1_tN_base	G_t1_tN_head	G_repeats_base_tN	S_t1	S_tN	S_t1_tN_base	S_t1_tN_head	S_repeats_base_tN	M_t1	M_tN	M_repeats_base_tN	unclassified'
printf '%s\n' "$columns" > "$out/verdicts.tsv"

while IFS= read -r case_path; do
    id=$(printf '%s' "$case_path" | tr '/' '_')
    raw=$out/raw/$id
    mkdir -p -- "$raw"
    domain=$(sed -n '1p' "$out/sources/$id.domain")
    unsupported=false
    grep -qx UNSUPPORTED "$out/sources/$id.domain" && unsupported=true
    for side in base head; do
        if [ "$side" = base ]; then bin=$base_bin; else bin=$head_bin; fi
        for t in 1 "$threads"; do
            w=t$t
            [ "$t" = 1 ] || w=tN
            solve "$bin" "$case_path" "$raw/$side.$w.out" --all --threads "$t" --color never
            solve "$bin" "$case_path" "$raw/$side.$w.json" --all --threads "$t" --stats --json
            normalized "$raw/$side.$w.out" > "$raw/$side.$w.text"
            cat -- "$raw/$side.$w.out.exit" >> "$raw/$side.$w.text"
            # A failed run is recorded as failed: its output is not
            # extracted, and `completed` marks the case incomplete.
            if [ "$(cat -- "$raw/$side.$w.json.exit")" = 0 ]; then
                semantic_of "$raw/$side.$w.json" "$raw/$side.$w.semantic"
                semantic_of "$raw/$side.$w.json" "$raw/$side.$w.evidence" evidence
                classified "$raw/$side.$w.json" > "$raw/$side.$w.receipts"
            else
                printf '{"failed":true}\n' | tee "$raw/$side.$w.semantic" > "$raw/$side.$w.evidence"
                : > "$raw/$side.$w.receipts"
            fi
            for class in G S M; do
                family_of "$raw/$side.$w.receipts" "$class" > "$raw/$side.$w.$class"
            done
            solve "$bin" "$case_path" "$raw/$side.$w.bounded.json" --answers 2 --threads "$t" --json
            if [ "$(cat -- "$raw/$side.$w.bounded.json.exit")" = 0 ]; then
                semantic_of "$raw/$side.$w.bounded.json" "$raw/$side.$w.bounded.semantic"
            else
                printf '{"failed":true}\n' > "$raw/$side.$w.bounded.semantic"
            fi
        done
    done
    text_repeats=same
    g_repeats=same
    repeats_complete=complete
    index=1
    while [ "$index" -le "$repeats" ]; do
        solve "$base_bin" "$case_path" "$raw/repeat.$index.out" --all --threads "$threads" --color never
        normalized "$raw/repeat.$index.out" > "$raw/repeat.$index.text"
        cat -- "$raw/repeat.$index.out.exit" >> "$raw/repeat.$index.text"
        [ "$(same "$id.text_repeat.$index" "$raw/base.tN.text" "$raw/repeat.$index.text")" = same ] \
            || text_repeats=differs
        solve "$base_bin" "$case_path" "$raw/repeat.$index.json" --all --threads "$threads" --stats --json
        # An incomplete repeat is no sample: a run stopped during search can
        # agree on grounding and widen the varying fields with partial
        # search receipts.
        if ! repeat_complete "$raw" "$index"; then
            repeats_complete=incomplete
            index=$((index + 1))
            continue
        fi
        classified "$raw/repeat.$index.json" > "$raw/repeat.$index.receipts"
        for class in G S M; do
            family_of "$raw/repeat.$index.receipts" "$class" > "$raw/repeat.$index.$class"
        done
        [ "$(same "$id.G_repeat.$index" "$raw/base.t1.G" "$raw/repeat.$index.G")" = same ] \
            || g_repeats=differs
        index=$((index + 1))
    done
    for class in S M; do
        if [ "$repeats_complete" = complete ]; then
            varying_fields "$raw/base.tN.$class" "$raw"/repeat.*."$class" > "$raw/varying.$class" \
                || fail_setup "cannot compare the repeats of $case_path"
        else
            : > "$raw/varying.$class"
        fi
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
            "$repeats_complete" \
            "$(same "$id.text_t1" "$raw/base.t1.text" "$raw/head.t1.text")" \
            "$(text_many "$id.text_tN" "$raw/base.tN.text" "$raw/head.tN.text")" \
            "$(same "$id.text_t1_tN_base" "$raw/base.t1.text" "$raw/base.tN.text")" \
            "$(same "$id.text_t1_tN_head" "$raw/head.t1.text" "$raw/head.tN.text")" \
            "$text_repeats" \
            "$(semantic_same "$id.semantic_t1" "$raw/base.t1.semantic" "$raw/head.t1.semantic")" \
            "$(semantic_same "$id.semantic_tN" "$raw/base.tN.semantic" "$raw/head.tN.semantic")" \
            "$(semantic_same "$id.semantic_t1_tN_base" "$raw/base.t1.semantic" "$raw/base.tN.semantic")" \
            "$(semantic_same "$id.semantic_t1_tN_head" "$raw/head.t1.semantic" "$raw/head.tN.semantic")" \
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
            "$(receipts_many_sampled "$id.S_tN" "$raw/base.tN.S" "$raw/head.tN.S" "$raw/varying.S")" \
            "$(same "$id.S_t1_tN_base" "$raw/base.t1.S" "$raw/base.tN.S")" \
            "$(same "$id.S_t1_tN_head" "$raw/head.t1.S" "$raw/head.tN.S")" \
            "$s_repeats" \
            "$(same "$id.M_t1" "$raw/base.t1.M" "$raw/head.t1.M")" \
            "$(receipts_many_sampled "$id.M_tN" "$raw/base.tN.M" "$raw/head.tN.M" "$raw/varying.M")" \
            "$m_repeats" \
            "$unclassified"
        printf '\n'
    } >> "$out/verdicts.tsv"
done < "$out/cases.txt"

summarize
status=$?
cat -- "$out/summary.tsv"
exit "$status"
