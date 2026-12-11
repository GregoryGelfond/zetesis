#!/bin/sh
# Mutant executable for the byte-identity self-test (self-test.sh).
#
# Runs the zetesis named by $REAL_ZETESIS with the given arguments, then
# plants the one defect that $MUTANT names, so that the harness verdict
# designed to catch it must fail. $MUTANT_STATE names a directory for
# mutants that count invocations. Any other $MUTANT value plants nothing.
real=$REAL_ZETESIS
case " $* " in *" --json "*) json=1 ;; *) json=0 ;; esac
case " $* " in *" --stats "*) stats=1 ;; *) stats=0 ;; esac
case " $* " in *" --threads 1 "*) one=1 ;; *) one=0 ;; esac
case " $* " in *" --all "*) all=1 ;; *) all=0 ;; esac
tmp=$(mktemp) || exit 99
"$real" "$@" > "$tmp"
status=$?
case $MUTANT in
    text)      # an atom added to the first printed answer, text only
        if [ $json = 0 ]; then sed '/^Answer: 1$/{n;s/$/ planted(1)/;}' "$tmp"; else cat "$tmp"; fi ;;
    semantic)  # the last answer dropped from the full JSON family
        if [ $json = 1 ] && [ $all = 1 ]; then jq -c '.models |= .[0:-1]' "$tmp"; else cat "$tmp"; fi ;;
    grounding) # one grounding receipt raised by one, at every worker count
        if [ $stats = 1 ]; then jq -c 'if .statistics.grounding_attribution.measurements.coherence.work.atom_lookups != null then .statistics.grounding_attribution.measurements.coherence.work.atom_lookups += 1 else . end' "$tmp"; else cat "$tmp"; fi ;;
    search)    # search work raised by one at one worker only
        if [ $stats = 1 ] && [ $one = 1 ]; then jq -c '.statistics.search.work += 1' "$tmp"; else cat "$tmp"; fi ;;
    field)     # a new statistics object the table does not classify
        if [ $stats = 1 ]; then jq -c '.statistics.execution = {"novel_counter": 1}' "$tmp"; else cat "$tmp"; fi ;;
    failed)    # every run fails: exit 2, no answers, a failed outcome
        if [ $json = 1 ]; then jq -c '.models = [] | .outcome.status = "failed" | .outcome.completion = null | .outcome.coverage = null | .outcome.error = {"kind": "planted"} | .statistics = null' "$tmp"; fi
        rm -f "$tmp"; exit 2 ;;
    order)     # at many workers, the first two answers' atoms swapped (order only)
        if [ $json = 0 ] && [ $one = 0 ]; then awk -v f="$tmp" 'BEGIN{while((getline l < f)>0){if(l=="Answer: 1"){getline a1 < f} if(l=="Answer: 2"){getline b2 < f}}} /^Answer: 1$/{print;getline;print b2;next} /^Answer: 2$/{print;getline;print a1;next} {print}' "$tmp"; else cat "$tmp"; fi ;;
    orderplus) # as order, and an atom added to one answer
        if [ $json = 0 ] && [ $one = 0 ]; then awk -v f="$tmp" 'BEGIN{while((getline l < f)>0){if(l=="Answer: 1"){getline a1 < f} if(l=="Answer: 2"){getline b2 < f}}} /^Answer: 1$/{print;getline;print b2" planted(1)";next} /^Answer: 2$/{print;getline;print a1;next} {print}' "$tmp"; else cat "$tmp"; fi ;;
    falseleaf) # the first false-valued statistics field removed, one worker
        if [ $stats = 1 ] && [ $one = 1 ]; then jq -c '([.statistics | paths(type == "boolean" and . == false)][0]) as $p | if $p then delpaths([["statistics"] + $p]) else . end' "$tmp"; else cat "$tmp"; fi ;;
    boundedlie) # a bounded run claims an exhausted search
        if [ $json = 1 ] && [ $all = 0 ]; then jq -c 'if .outcome.completion == "requested_models" then .outcome.completion = "exhausted" | .outcome.coverage = "exhausted" else . end' "$tmp"; else cat "$tmp"; fi ;;
    bounded1)  # a bounded run at one worker loses its last answer
        if [ $json = 1 ] && [ $all = 0 ] && [ $one = 1 ]; then jq -c '.models |= .[0:-1] | .outcome.published_models -= 1' "$tmp"; else cat "$tmp"; fi ;;
    grepeat)   # grounding work raised on every many-worker stats run after the first
        if [ $stats = 1 ] && [ $one = 0 ]; then
            key=$(printf '%s' "$2" | tr '/' '_'); n=$(cat "$MUTANT_STATE/$key" 2>/dev/null || echo 0); n=$((n + 1)); echo $n > "$MUTANT_STATE/$key"
            if [ $n -gt 1 ]; then jq -c '.statistics.grounding_attribution.measurements |= with_entries(.value.work |= (if . == null then . else with_entries(.value += 1) end))' "$tmp"; else cat "$tmp"; fi
        else cat "$tmp"; fi ;;
    stableN)   # a stable search count raised at many workers only
        if [ $stats = 1 ] && [ $one = 0 ]; then jq -c '.statistics.search.decisions += 1' "$tmp"; else cat "$tmp"; fi ;;
    memoryN)   # a storage receipt raised at many workers only (recorded, not required)
        if [ $stats = 1 ] && [ $one = 0 ]; then jq -c 'if .statistics.search.candidate_regions.learning_occupancy.peak_bytes != null then .statistics.search.candidate_regions.learning_occupancy.peak_bytes += 1 else . end' "$tmp"; else cat "$tmp"; fi ;;
    numbering) # at many workers, the second answer renumbered 1 without moving it
        if [ $json = 0 ] && [ $one = 0 ]; then sed 's/^Answer: 2$/Answer: 1/' "$tmp"; else cat "$tmp"; fi ;;
    nostats)   # a --stats run without its statistics object
        if [ $stats = 1 ]; then jq -c 'del(.statistics)' "$tmp"; else cat "$tmp"; fi ;;
    projmerge) # under projection, every representative loses its full model
        if [ $json = 1 ]; then jq -c 'if .outcome.projection != null then .models |= map(.model.full_model = []) else . end' "$tmp"; else cat "$tmp"; fi ;;
    repeatfail) # every many-worker stats run after the first stops during search
        if [ $stats = 1 ] && [ $one = 0 ]; then
            key=$(printf '%s' "$2" | tr '/' '_'); n=$(cat "$MUTANT_STATE/$key" 2>/dev/null || echo 0); n=$((n + 1)); echo $n > "$MUTANT_STATE/$key"
            if [ $n -gt 1 ]; then jq -c '.outcome.completion = "interrupted" | .outcome.coverage = "partial"' "$tmp"; rm -f "$tmp"; exit 3; fi
        fi
        cat "$tmp" ;;
    *) cat "$tmp" ;;
esac
rm -f "$tmp"
exit "$status"
