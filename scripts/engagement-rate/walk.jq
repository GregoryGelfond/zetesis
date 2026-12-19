# One walk's receipt from a `solve --json --stats` document, for
# scripts/engagement-rate.sh. The script gives the case, the region workers
# asked for, the threads passed, the round and the process's exit status.
#
# The receipt keeps the parallel region walk's record
# (statistics.search.candidate_regions.workers): the workers configured, the
# threshold in force (engagement_work), the engagement state, the
# coordinator's work and its walking time. Its rate is the coordinator's
# work per microsecond of walking. Its reason says whether the walk counts
# toward the rate and, if not, why; the first that applies is given:
#   exit N        the run did not succeed;
#   incomplete    the search did not exhaust;
#   no walk       the run walked no parallel region walk;
#   configured N  the walk had another number of workers than asked for;
#   not_begun     the walk never began;
#   no rate       the coordinator charged no work or took no time;
#   short         the coordinator's work stayed below half the threshold,
#                 so the walk ended far from the engagement decision;
#   counted       otherwise.
.statistics.search.candidate_regions.workers as $walk
| {
    case: $case,
    workers: $workers,
    threads: $threads,
    round: $round,
    exit: $exit,
    completion: .outcome.completion,
    configured: $walk.configured,
    threshold: $walk.engagement_work,
    engagement: $walk.engagement,
    work: $walk.coordinator_work,
    walking_ns: $walk.walking_ns
  }
| .rate = (if (.work // 0) > 0 and (.walking_ns // 0) > 0
           then 1000 * .work / .walking_ns else null end)
| .reason = (if .exit != 0 then "exit \(.exit)"
             elif .completion != "exhausted" then "incomplete"
             elif $walk == null then "no walk"
             elif .configured != .workers then "configured \(.configured)"
             elif (.engagement == "engaged" or .engagement == "unengaged") | not
             then .engagement
             elif .rate == null then "no rate"
             elif .threshold != null and 2 * .work < .threshold then "short"
             else "counted" end)
| .counted = (.reason == "counted")
