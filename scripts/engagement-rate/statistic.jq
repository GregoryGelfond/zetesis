# The coordinator's work rate near engagement, from the walk receipts of
# scripts/engagement-rate.sh, read with --slurp. $cost is the engagement
# cost per worker in microseconds; $view is "programs" or "summary".
#
# Each program's rate at a worker count is the median rate of its counted
# walks there. The statistic is over programs, not walks, so a program with
# many walks weighs no more than one with few: per worker count, the median
# of the programs' rates, their quartiles and their extremes. A program's
# rate implies the threshold per worker that would engage it after `cost`
# microseconds per worker of walking, its rate times `cost`; the ratio of
# the threshold in force to that one is below 1 when the walk engages
# earlier than the cost intends and above 1 when later. A program whose
# ratio lies outside 0.8 to 1.25 is marked `outside`. The median over all
# counted walks, the statistic of the earlier record, is given beside.

def median:
  sort
  | if length == 0 then null
    elif length % 2 == 1 then .[(length - 1) / 2]
    else (.[length / 2 - 1] + .[length / 2]) / 2 end;

# Linear interpolation between the closest ranks.
def quantile($q):
  sort
  | if length == 0 then null
    else ($q * (length - 1)) as $p
      | ($p | floor) as $i
      | if $i + 1 < length then .[$i] + ($p - $i) * (.[$i + 1] - .[$i])
        else .[$i] end
    end;

def round1: . * 10 | round / 10;

def programs:
  map(select(.counted))
  | group_by([.workers, .case])
  | map({
      workers: .[0].workers,
      case: .[0].case,
      walks: length,
      engaged: (map(select(.engagement == "engaged")) | length),
      rate: (map(.rate) | median),
      per_worker: (if .[0].threshold == null then null
                   else .[0].threshold / .[0].workers end)
    })
  | map(.implied = (.rate * $cost | round)
        | .ratio = (if .per_worker == null or .implied == 0 then null
                    else .per_worker / .implied end)
        | .outside = (.ratio != null and (.ratio < 0.8 or .ratio > 1.25)));

def summary($walks):
  programs
  | group_by(.workers)
  | map(.[0].workers as $w
        | (map(.rate)) as $rates
        | {
            workers: $w,
            programs: length,
            median: ($rates | median),
            q1: ($rates | quantile(0.25)),
            q3: ($rates | quantile(0.75)),
            min: ($rates | min),
            max: ($rates | max),
            outside: (map(select(.outside)) | length),
            pooled: ($walks | map(select(.counted and .workers == $w) | .rate) | median)
          });

. as $walks
| if $view == "programs" then
    (["workers", "case", "walks", "engaged", "rate", "per_worker",
      "implied", "ratio", "outside"] | @tsv),
    (programs | sort_by([.workers, .rate])[]
     | [.workers, .case, .walks, .engaged, (.rate | round1), .per_worker,
        .implied, (if .ratio == null then null else .ratio * 100 | round / 100 end),
        .outside] | @tsv)
  else
    (["workers", "programs", "median", "q1", "q3", "min", "max",
      "implied_at_median", "outside", "pooled_walk_median"] | @tsv),
    (summary($walks)[]
     | [.workers, .programs, (.median | round1), (.q1 | round1),
        (.q3 | round1), (.min | round1), (.max | round1),
        (.median * $cost | round), .outside, (.pooled | round1)] | @tsv),
    "",
    (["reason", "walks"] | @tsv),
    ($walks | group_by(.reason)[] | [.[0].reason, length] | @tsv)
  end
