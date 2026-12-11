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
# Under `#project` an answer is a class: the CLI prints one full
# representative of each restriction to the projection domain, and which
# representative it prints is not part of the result. The JSON does not
# carry the domain; the harness reads it from the program's `#project
# NAME/ARITY.` directives and passes it as `--argjson domain` (a list of
# {predicate, arity, sign}). A projected answer is compared by its
# representative restricted to that domain, its shown atoms and terms and
# its costs, with the projection's completeness and its counts of
# representatives and duplicates. With no domain, or with `--argjson
# unsupported true` for a `#project` form the harness cannot read, a
# projected document yields {"unsupported": true}, which the harness
# reports as a failure rather than compare displays. With `--arg part
# evidence` the program prints instead the representatives' full models and
# the projection's work and bytes, which the harness records but does not
# require equal.
def canonical:
  if type == "object" then
    to_entries | sort_by(.key) | map(.value |= canonical) | from_entries
  elif type == "array" then map(canonical)
  else . end;

def atom_text: canonical | tojson;

def in_domain($domain):
  . as $atom
  | any($domain[]; .predicate == $atom.predicate
        and .arity == (($atom.arguments // []) | length)
        and .sign == $atom.sign);

($ARGS.named.part // "semantic") as $part
| ($ARGS.named.domain // []) as $domain
| ($ARGS.named.unsupported // false) as $unsupported
| .outcome as $outcome
| ($outcome.projection != null) as $projected
| reduce (.models // [])[] as $entry (
    {table: [], answers: []};
    .table += ($entry.model.atoms // [])
    | .table as $table
    | .answers += [{
        full: ([($entry.model.full_model // [])[] | $table[.] | atom_text] | sort),
        projected: ([($entry.model.full_model // [])[] | $table[.]
                     | select(in_domain($domain)) | atom_text] | sort),
        shown_atoms: ([($entry.model.shown.atom_indices // [])[] | $table[.] | atom_text] | sort),
        shown_terms: ([($entry.model.shown.terms // [])[] | atom_text] | sort),
        costs: ($entry.model.costs | canonical)
      }]
  )
| if $part == "evidence" then
    {
      projection: (if $projected then $outcome.projection | {work, retained_bytes, peak_bytes} | canonical
                   else null end),
      representatives: (if $projected then [.answers[].full] | sort else null end)
    }
  elif $projected and ($unsupported or ($domain | length) == 0) then
    {unsupported: true}
  else
    {
      outcome: {
        status: $outcome.status,
        completion: $outcome.completion,
        coverage: $outcome.coverage,
        published_models: $outcome.published_models,
        projection: (if $projected then $outcome.projection
                       | {complete, representatives, duplicates} | canonical
                     else null end),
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
      answers: (.answers
                | map(if $projected then del(.full) else del(.projected) end)
                | sort_by(tojson))
    }
  end
