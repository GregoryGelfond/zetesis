# Receipts of one `solve --stats --json` document (verdict c).
#
# Output: one line per populated statistics leaf, sorted:
#   <class path> TAB <exact path> TAB <value>
# The class path writes array positions as `[]`, for lookup in
# receipt-families.tsv; the exact path keeps them, for comparison. Null
# leaves are omitted: an object absent on this route reports no receipt.

# `false` is a leaf like any other. `paths(scalars)` would drop it, because
# `paths(f)` uses f's value as its condition; leaves are chosen by type.

.statistics
| paths(type == "boolean" or type == "number" or type == "string") as $path
| getpath($path) as $value
| [
    ($path | map(if type == "number" then "[]" else . end) | join(".")),
    ($path | map(tostring) | join(".")),
    ($value | tojson)
  ]
| join("\t")
