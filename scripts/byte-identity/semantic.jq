# Semantic family of one `solve --json` document (verdict b).
#
# Input: the document. Output: one canonical JSON value that two runs share
# exactly when they report the same semantic result:
#   - the answer family as a sorted list of answers, duplicates kept, so
#     multiplicities count and enumeration order does not;
#   - each answer's full model and shown atoms and terms as sorted sets of
#     canonical atoms, and its cost vector;
#   - the outcome's status, completion, coverage, published count,
#     projection, interruption, publication stop and error;
#   - for optimization, optimality, the number of tied optima and the
#     optimal costs.
#
# Excluded, as search receipts rather than semantics: `verified_models`,
# `checked`, `optimization.scored_models` and `optimization.work`.
#
# The atom table is streamed: each model lists the atoms it introduces and
# indexes the table accumulated in model order. This program rebuilds it.

def canonical:
  if type == "object" then
    to_entries | sort_by(.key) | map(.value |= canonical) | from_entries
  elif type == "array" then map(canonical)
  else . end;

def atom_text: canonical | tojson;

.outcome as $outcome
| reduce (.models // [])[] as $entry (
    {table: [], answers: []};
    .table += ($entry.model.atoms // [])
    | .table as $table
    | .answers += [{
        full: ([($entry.model.full_model // [])[] | $table[.] | atom_text] | sort),
        shown_atoms: ([($entry.model.shown.atom_indices // [])[] | $table[.] | atom_text] | sort),
        shown_terms: ([($entry.model.shown.terms // [])[] | atom_text] | sort),
        costs: ($entry.model.costs | canonical)
      }]
  )
| {
    outcome: {
      status: $outcome.status,
      completion: $outcome.completion,
      coverage: $outcome.coverage,
      published_models: $outcome.published_models,
      projection: ($outcome.projection | canonical),
      interruption: ($outcome.interruption | canonical),
      publication_stop: ($outcome.publication_stop | canonical),
      error: ($outcome.error | canonical),
      optimization: (
        if $outcome.optimization == null then null
        else {
          optimal: $outcome.optimization.optimal,
          tied_models: $outcome.optimization.tied_models,
          costs: ($outcome.optimization.costs | canonical)
        } end)
    },
    answers: (.answers | sort_by(tojson))
  }
