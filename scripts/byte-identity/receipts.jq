# Receipts of one `solve --stats --json` document (verdict c).
#
# Output: one line per populated statistics leaf, sorted:
#   <class path> TAB <exact path> TAB <value>
# The class path writes array positions as `[]`, for lookup in
# receipt-families.tsv; the exact path keeps them, for comparison. Null
# leaves are omitted: an object absent on this route reports no receipt.

.statistics
| paths(scalars) as $path
| getpath($path) as $value
| select($value != null)
| [
    ($path | map(if type == "number" then "[]" else . end) | join(".")),
    ($path | map(tostring) | join(".")),
    ($value | tojson)
  ]
| join("\t")
