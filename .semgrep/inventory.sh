#!/bin/sh
# Inventory of the review rules' findings in this checkout, one item per
# line, sorted: rule TAB file TAB first line of the finding. Run it in a
# base and a head checkout and compare with `comm -23 base head` to list
# items present only at the base, which a baseline scan cannot report
# (see the header of zetesis.yml). Status 0 means that every stage
# succeeded; any other status means that the inventory is not to be used.
set -u
here=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd) || exit 2
cd -- "$here/.." || exit 2
# A pipeline reports only its last stage, so each stage writes a file and is
# checked on its own. The files are removed on every way out, an interrupt
# included.
work=$(mktemp -d "${TMPDIR:-/tmp}/zetesis-inventory.XXXXXX") || exit 2
trap 'rm -rf -- "$work"' EXIT
trap 'exit 2' HUP INT TERM
# No time limit. By default Semgrep stops a rule on a file after 5 s and
# skips the file after three such stops, yet exits 0: on a loaded machine
# the findings of those files go missing from the inventory. The cost is
# that a pathological rule on one file can hold the inventory until it is
# interrupted.
semgrep scan --config .semgrep/zetesis.yml --json --quiet --metrics off \
    --timeout 0 > "$work/report.json" || exit 2
jq -r '.results[] | [(.check_id | sub("^.*\\."; "")), .path, .start.line] | @tsv' \
    "$work/report.json" > "$work/findings.tsv" || exit 2
# Semgrep withholds the matched text without a login, so the first line
# of each finding is read from the file itself.
while IFS="$(printf '\t')" read -r rule path line; do
    text=$(sed -n -e "${line}{" -e 's/^[[:space:]]*//' -e 's/[[:space:]]*$//' \
        -e p -e '}' "$path") || exit 2
    printf '%s\t%s\t%s\n' "$rule" "$path" "$text"
done < "$work/findings.tsv" > "$work/items.tsv" || exit 2
LC_ALL=C sort "$work/items.tsv"
