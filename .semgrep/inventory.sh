#!/bin/sh
# Inventory of the review rules' findings in this checkout, one item per
# line, sorted: rule TAB file TAB first line of the finding. Run it in a
# base and a head checkout and compare with `comm -23 base head` to list
# items present only at the base, which a baseline scan cannot report
# (see the header of zetesis.yml).
set -u
here=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd) || exit 2
cd -- "$here/.." || exit 2
# No time limit. By default Semgrep stops a rule on a file after 5 s and
# skips the file after three such stops, yet exits 0: on a loaded machine
# the findings of those files go missing from the inventory.
semgrep scan --config .semgrep/zetesis.yml --json --quiet --metrics off \
    --timeout 0 > "${TMPDIR:-/tmp}/zetesis-inventory.$$" || exit 2
# Semgrep withholds the matched text without a login, so the first line
# of each finding is read from the file itself.
jq -r '.results[] | [(.check_id | sub("^.*\\."; "")), .path, .start.line] | @tsv' \
    "${TMPDIR:-/tmp}/zetesis-inventory.$$" \
    | while IFS="$(printf '\t')" read -r rule path line; do
        printf '%s\t%s\t%s\n' "$rule" "$path" \
            "$(sed -n "${line}p" "$path" | sed -e 's/^[[:space:]]*//' -e 's/[[:space:]]*$//')"
    done | LC_ALL=C sort
status=$?
rm -f -- "${TMPDIR:-/tmp}/zetesis-inventory.$$"
exit "$status"
