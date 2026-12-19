# Region-worker engagement: start the workers once the walk has done the work their start costs

A parallel region walk used to start all of its worker threads at the first proposal, whatever the walk turned out to
need. This note makes the calling thread walk first, as the scalar walk does, and starts the workers only once the
walk has charged the search work that starting them costs. It is an execution choice: answer families and admission
are unchanged at every worker count and at every engagement point. The [execution
chapter](../book/architecture/execution.md) describes the walk.

The first form of this design started the workers after a delay of wall time. It is replaced by a threshold of the
coordinator's charged work under the rule that work decides: each decision reads the work account of the component
that makes it, and a clock may only bound, wait or report. The sections below state the work rule;
[Alternatives](#alternatives) says why the delay was replaced.

Paths are under `crates/zetesis-stable/src/ferraris/` unless another root is named. Measurement cells under
`scenarios/` and `standalone/` are in `examples/correctness/`, and those under `scalability/` in `examples/`.

## Status

| Part | Status |
|---|---|
| The coordinator-first walk, its record, the engagement operation, the retained coordinator state, the public API, the CLI's record, documentation and tests | Implemented |
| The engagement threshold by the coordinator's charged work, and the coordinator's query published at the threshold before a narrowing | Implemented |
| A worker's query published by its worker's charged work | Implemented |
| The threshold, 3,000 work per worker, with its records | Implemented; M1's rate measured, its cost not yet |
| Revisions to statements and tests the coordinator phase affects | Partly implemented; remaining sweep in Open review items |
| The measurement protocol M1–M6 and the acceptance (M5) | Open |

Answer identity has been checked on 108 programs (the 94 corpus cells, the scalability programs and the top-level
examples): every outcome (status, completion, coverage, published models, optimum and ties) and every family of models
is identical to the walk before the change, with the then default delay of wall time at 1, 2 and 14 workers and with
the delay forced to zero and to never at 14, 540 comparisons in all. At one worker the model sequence is the previous
one and repeats between runs. Answer families are compared after decoding the JSON stream's interned atoms to names; an optimization's
schedule receipts vary between runs at many workers before and after the change and are not compared.

The work rule was checked against the delay of wall time on 27 programs, 18 corpus cells and nine generated outside
the corpus, at 1, 2, 3, 8 and 14 threads: each program's count of answer sets, and the sorted family the solver prints
(for an optimization, the optimal answer sets), 270 comparisons with no difference and no incomplete run.

## Problem

`ParallelRegions` (`parallel_regions.rs`), the formula route's CPU region search for more than one worker and the
default for `--threads N` with N > 1, started its `workers` threads at the first proposal. A walk that ends before its
workers have anything to steal pays for their start, their idle spinning and wakes, and the coordinator's joins, and
gains nothing.

Measured with hyperfine on `scenarios/shortest-path/variant-01/01-basic.lp` (the attribution case) with `--all --backend cpu --json --stats`, 300 runs,
on a quiet host:

| Search, workers | Wall (mean ± σ) | System |
|---|---|---|
| regions, 1 (the scalar walk, no thread) | 3.266 ± 0.142 ms | 0.969 ms |
| regions, 14 | 3.544 ± 0.169 ms | 1.647 ms |
| clauses, 1 | 3.206 ± 0.153 ms | 0.942 ms |
| clauses, 14 | 3.227 ± 0.162 ms | 0.954 ms |

Fourteen region workers add 0.278 ms of wall time and 0.678 ms of system time to this walk, about 20 µs of wall and
48 µs of system per thread started; the clause search, which starts no thread here, shows no such cost. A scaling run
of 200 runs gives wall time above the scalar walk of 0.357, 0.065, 0.199 and 0.214 ms at 2, 4, 8 and 14 workers. The
two-worker point, about fifteen standard errors above the trend, is unexplained: it is either drift between
hyperfine's sequential batches or a cost of the two-worker walk itself (M2). These figures difference the eager walk
against the scalar walk, so they include the parallel structure's own cost; the engagement cost proper is the eager
walk against an unengaged walk of the same build (M1), and the structure's cost is the residual (M3).

Before the change this cost moved small fourteen-worker cases behind clingo: at high resolution zetesis was faster
than clingo 5.8.2 on 46 of 94 corpus cells at fourteen workers against 67 at one worker.

How many walks end early is the question the benefit rests on, so it was measured before implementation (M0) with the
scalar walk's phase timings on all 94 corpus cells. The walk alone takes 80 µs at the median (quartiles 51 and 166 µs);
with the caller's time between pulls, 188 µs (130 and 362 µs). At fourteen workers, where the delay is about 280 µs,
the walk ends within it on 76 of 94 cells, and within it counting the caller's time on 65. The 18 beyond are the six
n-queens variants (1.3–46 ms), task-allocation's larger mix (14.9 ms), send-money (3.0 ms), one task-allocation cell
(0.73 ms) and nine graph cells at 0.29–0.63 ms. At two workers, where the delay is about 40 µs, 13 walks end within it
on the walk alone and none with the caller's time, so the rule engages as before and saves little there. These
figures were taken for the delay of wall time; under the threshold, the walks that end below it are those whose work
stays below it, which M4 counts.

## Design

### The walk's record, and what it owns

The walk's state has two parts. **The record** says where the walk ran and what it did there, owns no resource, and
is what the observation reports; it replaces the old `started` flag:

| Variant | Holds | Entered |
|---|---|---|
| `NotBegun` | nothing | at construction |
| `Unengaged { since, elapsed, walking, work }` | the walk's beginning; the time to the end of the last stepping pull's coordinator part; the coordinator's time inside stepping pulls; the search work its account settled for the coordinator in them and in its delivery at the walk's end | at the first pull |
| `Engaged { after, walking, work, launched, spawn }` | when the workers started; the coordinator's walking time and settled work before then, its delivery at the handover included; the threads actually spawned; the spawn loop's wall duration | by the engagement operation |

**What the walk owns** is held beside it, present only while owned: the coordinator's retained cell, the channel's
receiver and sender, the worker handles and the deques. Between pulls, `NotBegun` holds no cell and no handle;
`Unengaged` holds no handle, and holds the cell exactly while the walk has neither ended, engaged nor been closed;
`Engaged` holds no cell. A pull changes the record only if it steps, so once the walk has ended, closed or engaged,
`statistics()` returns the same record on every later call.

**Configuration happens once, when the walk begins.** One `Arc::get_mut` synchronizes the budget and installs the
certificate and the timing flag, possible then because nothing yet holds a clone. Engagement only launches. A timing
enable made after the walk has begun is ignored for the whole walk, as a late enable already was.

| Operation | `NotBegun` | `Unengaged` | `Engaged` |
|---|---|---|---|
| `set_refuter` | installs | refuses, `LateConstraintRefuter` | refuses, `LateConstraintRefuter` |
| `restrict`, `tighten` | synchronize the budget, then charge | charge the shared allowance | charge the shared allowance |
| `permits_determined` | decides | refuses, `LateCertificate` | refuses, `LateCertificate` |
| `propose` | begins the walk | runs the coordinator loop | runs the receive loop |

Each refusal and synchronization happens at the same pull as before, the first. **The teardown**, run by `stop`, by
drop and by every failure path, is one operation in every state: close the walk; release the cell, if owned, through
the contained drop (a panic there raises `WorkerPanicked`, and the first stop raised stays the one reported); drop the
receiver and sender; join whatever handles exist, merging each joined worker's receipts and releasing every deque's
payloads and capacity; report the recorded stop. Every step is a no-op when nothing is owned, so a second teardown
changes nothing.

### Beginning the walk

The first pull polls cancellation (on cancellation the walk stays `NotBegun`), installs the configuration, records
`since` with zero work and enters `Unengaged`. With a threshold `T > 0` it creates the coordinator's cell; with `T = 0`
it creates none and engages at once, before any step, which is the previous eager walk; with no threshold
(`Engagement::Never`) the walk never engages. The coordinator's walker runs the size-specialized learned search only in
a walk that never engages, since one such search would hold up the workers' start for its whole length; the walk sets
this, so the coordinator's work does not depend on the name of the thread that pulls. Each pull receives what it may
still charge, `T` less the coordinator's work in earlier pulls. The threshold test is asked through a crate-internal test parameter of `propose_with`;
production passes `charged ≥ remaining`, and the in-crate tests pass a predicate that answers after chosen steps, so a
test can place engagement between two steps of one pull.

### The coordinator loop

In `Unengaged`, `propose` returns `None` if the walk is exhausted, then loops with these guards in order:

1. **Cancellation:** return it.
2. **A closed walk:** return the recorded stop if there is one, otherwise `Incomplete::ClosedEnumerator`. The receive
   loop gains the same rule; before, it returned `ClosedEnumerator` whenever its receiver was gone, so after `stop()` an
   engaged walk hid a recorded stop, against `propose`'s promise to return a raised stop on every later call.
3. **A resolved frontier:** end the pull's coordinator part, deliver what the coordinator learned, release the cell and
   the frontier storage, set `exhausted` and return `None`. The order matters: the cell's report holds the receipts of the leaves this pull stepped through.
   This guard precedes the threshold, so a walk resolved below its threshold ends without engaging.
4. **The threshold:** if the coordinator's charged work has reached it, end the pull's coordinator part, engage, and
   continue in the receive loop.
5. **A step:** take the newest region of deque 0 and advance it through the cell under the pull's lease. On a split or
   a region resolved without a model, iterate; on a model, return it; on an error or a panic, exit as below.

**Ending a pull's coordinator part** settles and drops the pull's lease, merges the coordinator's certificate and
reduct receipts into the merged totals and takes them, updates the record if the pull stepped, and folds the shared
allowance's spent totals into the caller's counters. The record's work is what the walk's account settled across the
pull's coordinator part, as the search limit counts it: the permits a refused charge had already taken and a
reservation's whole grant charged as it unwinds included, and the caller's charges between pulls, which the account
takes before the pull begins, excluded. A delivery of what the coordinator learned, at guard 3 or at engagement, adds
the work the account settles for it in the same way, on failure too. The merge is fallible (`CounterOverflow`), as the join's is.

**Exits.** A model ends the pull's part and returns. A step's error is raised as the shared stop first, so it is the
stop reported even if the merge then fails, and the teardown runs. A panic merges nothing: the panicking pull's
certificate and reduct receipts are discarded with the cell, as a panicked worker's report is, while its lease is
settled and a reservation in flight charges its whole grant as it unwinds. A failed merge raises `CounterOverflow`; at
a pull holding a model the model is returned and the stop follows on the next pull, so models arrive before the stop
as the module promises, and at any other exit the stop is returned at once, never `None`. A failed release returns
`WorkerPanicked`, never exhaustion.

**No pull steps a released cell.** The cell is released only when the walk ends at guard 3 (later pulls return at
`exhausted`), when it is closed (guard 2 returns), or at engagement (the record is no longer `Unengaged`). Between
iterations the outstanding count equals the length of deque 0, every other deque is empty, no worker exists and the
original sender is held; should guard 5 find no cell or an empty deque, the loop returns the internal-inconsistency
refusal `InvalidWitness` and never claims exhaustion.

**Termination.** Each iteration returns, engages or steps. A step splits a region on an open atom or resolves it, so
the regions form a finite tree (at most `2^(n+1) − 1` for n atoms).

### The per-region step

The worker loop and the coordinator loop drive one crate-private unit, `advance`: it steps one region through a
workspace under a lease, publishes the region's phase timings as the difference from the driver's baseline, and
resolves the region once when it is resolved. The drivers differ only in where regions come from (the worker's deque
or a steal; deque 0), where a model goes (the channel; the caller), how long a lease lives (until the worker steals,
waits or sends; one pull) and what an error does. "The coordinator steps as a worker steps" is a property of one
function, so a change to the per-region protocol is made once.

### Engagement

`engage_with` takes the thread spawn as a parameter; production passes the real spawn and the in-crate tests an
injected one. Its precondition is an `Unengaged` walk, neither ended nor closed, whose pull has ended its coordinator
part. It delivers what the coordinator learned, so the workers seed it, then releases the cell (a failed delivery
raises its error and a failed release `WorkerPanicked`; either tears down and returns, starting no thread),
reads the clock once, reserves `workers` handles, spawns the slots in order and, on success, drops the original sender
and enters `Engaged`. On a refused reservation or spawn it records `Engaged` with the threads actually launched before
any cleanup, raises `Allocation`, tears down (joining the launched subset and discarding the models it queued), folds
the joined subset's work into the caller's counters, and returns the stop. Slot 0's deque holds the coordinator's
remaining frontier, so worker 0 continues the depth-first walk and the others steal from it.

### The engagement threshold

**Rule.** The workers start once the coordinator's charged search work reaches the engagement threshold `T`. The work is
the walk's search account (`SearchStatistics.work`, the account `Limits::max_work` bounds), counted from the walk's
beginning, the first pull, after the enumeration's original index is built. Only the coordinator charges before
engagement, so its work at each point of the walk is a function of the program, the caller's restrictions and the
threshold: the same on every run and every host. The caller's time between pulls does not count, and no clock is read
on the path to the decision. The threshold is checked on entry to each coordinator iteration, so after each step that
returned no model, and before each narrowing of a leaf's proper-subset query that a step runs. A narrowing in progress
is never interrupted, so a walk can engage past `T` by the work of the step or the narrowing in progress when its work
reaches `T`.

**The coordinator's query.** A step whose leaf the proper-subset query decides passes the threshold test to that
query, which asks it before each narrowing, the root's included, with the work charged so far (`Publication::due`).
Once the work has reached `T`, the query stops before that narrowing and publishes its pending regions to the published
regions of deque 0, the step returns, and the pull engages at once, so the workers serve the query the coordinator
began. Under `QueryDivision::Never` the test is not passed, the query runs to its end, and the walk engages at the next
iteration. So the coordinator's query is published once its work reaches the threshold, checked at narrowing
boundaries. The first form of this design said that a step is never interrupted while its code published the query at
the deadline; the two now agree.

**The objective is the invocation's wall time**, the latency a caller and the corpus campaign see; system time is a
co-benefit and is reported. In the rent-or-buy argument the rent is walking without workers and the buy price `B(w)` is
the wall time engaging `w` workers adds: their spawns, start-up, idle spinning and wakes, and the final joins. The rule
measures the rent by the walk's own work in place of its wall time.

**Estimator.** `T = w × k`, with `w` the configured workers, since engagement starts all of them, and `k` a documented
constant, `ENGAGEMENT_WORK_PER_WORKER` in `parallel_regions.rs`: the work the coordinator charges, at its median rate
near engagement, in the wall time one worker's start costs, `k = c × r`. The cost `c` is the observation record "The
region workers' engagement cost" (19.9 µs per worker at fourteen workers, a fit of 19.8 µs over 2–14 workers, so 20 µs),
and the rate `r` is the record "The coordinator's work rate near engagement" (the median of the programs' rates, 129 to
170 work per µs by worker count and 159 over all, measured by M1's rate procedure on a quiet host). Both are in the
[observation records](../book/reference/observations/README.md). M1's rule gives 2,600 to 3,400 work by worker count and
3,200 over all, each within 0.8 to 1.25 times 3,000, so `k` stays 3,000 work, and `T` is 42,000 at fourteen workers.
Measuring `B` at run time would mean starting a thread, which costs about what it measures, on every invocation.

**What the estimator does not see.** The rate differs by program: at 2 workers from 46.5 to 309.8 work per µs (quartiles
103.5 and 177.6), so `k` is about 65 µs of walking on the slowest program and 10 µs on the fastest. A delay of wall time
depends on the host through `c`; the threshold also depends on the host through `c` and `r`, adds this dependence on the
program, and removes the dependence of the decision on the host's speed and load. M1 measures `c` and `r` on the
engaging build; its rate is measured, its cost not yet.

**The cost model.** In an idealized rent-or-buy model, with the walk's rate `r` constant, delaying engagement to work
`T` forgoes at most `T/r` of overlap, and a walk that ends below `T` avoids the engagement cost `B`. The model assumes
that the threshold is observed at once and that the remaining work and the rates are the same after engagement. Its
worst case is a walk that ends just after `T`: the rule pays `T/r + B` where the better choice paid `min(T/r, B)`, a
ratio of `1 + max(T/(rB), rB/T)`, which is 2 at `T = rB` and at most 2.25 while `T/(rB)` lies in [0.8, 1.25], the
band M1 requires. The implementation observes the threshold only at step and narrowing boundaries, and the rate differs
between programs and runs at different speeds on different hosts. This model therefore motivates the threshold but
does not bound completion-time differences. M5 checks the invocation's measured overhead.

**The caller's time is not counted.** The first form of this design counted the caller's time between pulls toward
the delay; that decision is withdrawn. What is given up is the overlap of the workers with the caller's own work per
model. Under the delay, a caller that spent time on each model, printing it or computing with it, brought engagement
forward, so the workers walked while the caller worked. Under the threshold, a walk that charges little work per model
stays on the calling thread however long its caller takes, and the caller's work and the walk's alternate. What is
gained is that the decision is a function of the program and the worker count, with the caller's restrictions, not of
the host's speed or load: a walk engages at the same point on every run, a test states its engagement without a clock,
and a small walk is no longer carried past the delay by its caller's per-model work into an engagement that pays `B`
for little.

**Observed consequence.** Where a walk engages decides whether its workers race to the first answer. On two
strategic-companies programs with 29 and 269 answer sets, printing one answer, 300 runs at each point: at fourteen
threads (thirteen region workers) every run under the delay printed the same answer, since no walk engaged before its
first answer; under the threshold the walks engaged before it, and the runs printed 8 and 14 different answers. At
three and eight threads both rules printed between 2 and 7 different answers, since engaged workers raced there under
either rule. So with the threshold the first printed answer of a multi-answer program varies at fourteen threads on
such programs, as it already did at three and eight; the answer-set family is unchanged. The threshold makes the
engagement decision reproducible, not the order in which answers arrive.

### Parameter and public surface

- `Engagement` selects the threshold: `AfterStartCost` (the default, `T = w × k`, the work the workers' start costs),
  `Immediate` (`T = 0`, the previous behaviour), `AfterWork(u64)` (a threshold of the caller's choice; zero is
  `Immediate`) and `Never` (no threshold: the walk stays on the calling thread).
- `StableModels::with_region_workers_engaging(theory, workers, engagement, limits, cancellation)` takes it;
  `with_region_workers` keeps its signature and uses the default; `ParallelRegions::new` takes the engagement.
- It is not a `Limits` field, since a threshold for starting workers is not a ceiling, and it has no CLI option: the
  solve crate uses the default. The constant is crate-private, and the public contract states it in prose.
- The region statistics gain a workers record (`regions.rs`): `engagement: RegionWalkEngagement` (`NotBegun`,
  `Unengaged`, `Engaged`, with `label()` returning the stable identifiers `not_begun`, `unengaged` and `engaged`;
  `Unengaged` and `Engaged` carry the coordinator's settled `work`) and `engagement_work: Option<u64>`, `None` for a
  walk that never engages. The CLI writes each state's keys through one record, with `engagement_work` `null` in JSON
  and `never` in the human line for such a walk, and the coordinator's work as `coordinator_work`.

### A worker's query publication

A worker that decides a leaf asks, before each narrowing of the leaf's proper-subset query, whether to publish the
query for idle workers to serve (`QueryDivision::WhenIdle`, the default). The first rule read the clock, and no design
argued for it: the query was due once it had run for the per-worker engagement cost `c` since its first narrowing,
while another worker waited idle. The query is now due once its worker has charged `k` search work since the query's
first ask, before its first narrowing, while another worker waits idle at the gate.

- **The unit is the worker's charged search work.** The decision is the worker's, and the budget already keeps the
  worker's account and charges each narrowing to it; the query reads that account at each ask. For a given query the
  publication point is therefore the same on every run, while whether a worker is idle at the gate still depends on the
  schedule.
- **The threshold is `k`,** one worker's engagement work (`PUBLICATION_WORK` in `parallel_regions/inner.rs`). The
  argument for the clock rule was a rent-or-buy bound: publishing copies the candidate's node truth and atoms and moves
  at most `|M| + 1` pending regions, which costs less than a thread's start, so a query that has run for a thread's
  start has spent about what its publication costs, or more. `k` is that start in work at the walk's calibrated rate,
  so the same argument holds in work, and one constant and one calibration serve both decisions.
- **Counting narrowings since the first ask,** with a threshold of one, publishes at the second ask. It guards nothing
  on a query whose narrowings are cheap, where a publication and a wake cost more than the narrowings saved, and it
  adds a second unit with no calibration of its own. It is not adopted. On two 2QBF programs at one thread, the search
  work outside candidate reading, divided by the reduct regions, is about 5,800 and 11,600 work per narrowing, more
  than `k`, so the work rule publishes at the second ask there, as the clock rule did with narrowings of 43 to 62 µs
  against its 20 µs.
- The idle count the rule reads is unchanged. A waiter counts as idle only during its timed wait, which is a separate
  question; the wait only bounds how long a worker sleeps.
- `k` is calibrated on the coordinator's rate, not on a worker's rate inside its subset queries.

### What the coordinator retains between pulls

A worker reuses its workspaces across regions; the coordinator reuses them across pulls. Its state is a self-cell, as
the scalar walk's retained filter is: the owner is a clone of the shared structure's `Arc`, and the dependent holds the
coordinator's workspaces (narrowing scratch, reduct-membership state, certificate workspace, region-filter checker,
retired knowledge), its report and its phase-timing baseline. The checker is prepared once, on the first region not
refuted by original narrowing, and retained across pulls, so the `ConstraintRefuter` retention contract holds. The cell's
parts start empty, so creating it costs one small allocation, and nothing for a walk that engages at once. It is
released at the walk's end in the coordinator phase, at engagement and by the teardown, always through the contained
drop, so a checker whose teardown panics becomes `WorkerPanicked`, never exhaustion.

**Filter receipts.** On a filtered walk the coordinator's preparation is counted as every worker's is: a walk that never
engages prepares at most one checker (before, up to `workers`), and one that engages at most `workers + 1`, because the
coordinator's checker is released at engagement, not handed on. On the hybrid route each preparation builds a
constraint checker charged to the shared constraint allowance.

**Receipts.** Region counts, candidates and countermodel counts reach the live counters inside the step, as a worker's
do; phase timings after each step, as a difference from the baseline; certificate and reduct receipts are merged and
taken when each coordinator pull ends, including one that fails with a typed stop and the one that engages, and are
then reset. Each merge adds only that pull's work, and merged peak bytes take the larger value. The implementation
found that the merge dropped `ReductStatistics::peak_workspace_bytes`, so every parallel walk had reported zero; it is
now merged as a maximum.

## Correctness

The change schedules the existing region walk: every leaf is decided by the same certificate or reduct query, the
partition law is unchanged, and membership certificates take nothing from the schedule or from narrowing knowledge.
Before engagement the coordinator walks deque 0 depth-first, which is the scalar walk's order, so models arrive in the
scalar walk's order; at engagement the remaining frontier passes, intact, to worker 0's deque, and the walk continues
as the eager walk would from that frontier. No region is stepped twice or dropped: the frontier is either in deque 0 or
in the workers' deques, and the outstanding count is unchanged across the handoff. Answer families are therefore exact
at every worker count and engagement point. Failures stay failures: cancellation, exhausted resources, panics and
refused launches are returned as stops and never become exhaustion.

**What changes in output.** The region statistics gain the workers record. Until the workers start, models arrive in
the coordinator's depth-first order, which is the scalar walk's and still the schedule's. On a filtered walk the
coordinator's checker counts among the preparations. The coordinator's certificate and reduct receipts reach the
enumeration after each of its pulls, so a snapshot taken in the coordinator phase holds them. Under `Immediate` a first
pull that observes cancellation returns before launching any worker. The `Parallel regions` diagnostic line and the
`ParallelRegions` observation say that the workers start once the walk has charged the work their start costs. Where a
walk engages depends on its program and worker count, not on the host, so a walk that engages before its first answer
does so on every run; the observed consequence for the first printed answer is stated with the rule.

## Costs

One clock read at the entry of each coordinator pull and one at the end of a pull that stepped, for the record only;
`walking` adds each stepping pull's duration from them. The record's work takes two reads of the account's settled
work, under its lock, at the same two points, and two more around a delivery. The threshold test compares the pull's charged work, a counter
the step already keeps, on entry to each iteration and before each narrowing of a leaf query; it reads no clock. With
`--stats`, per-step phase timing adds its two clock reads and live publication per step in the coordinator phase, as
the scalar walk pays two per pull. The cell costs one small allocation. A walk that ends below `T` avoids the
engagement cost `B(w)`; M5 measures the net saving and the overhead of walks that engage against the eager walk.

## Tests

The implementation's tests cover the coordinator loop's guards and exits, the record's states, the teardown in every
state (including a stopped walk that never began releasing its frontier storage to zero capacity, and a refused launch
joining the started subset), the closed-walk rule, the mid-pull handoff (a positive-program certificate whose loops give
leaves refuted between the steps of one pull, and the tight certificate, whose merged checks are counted once across
the handoff), the receipts of an unengaged walk against the scalar walk's, a panicking pull's receipts and counters, the
retained checker and the filter's preparation counts, and the CLI's record in both output forms. The handoff's
threshold test answers once the pull has stepped, past a refuted leaf where the test asks for one, with more than one
region in deque 0, and asserts that it answered. The caller's counters are compared with the allowance's spent totals
after the workers have joined. The record's work equals the work the walk's account settled for the coordinator on a
walk that ends by delivering what it learned, on one that delivers it at engagement, on one stopped at each work limit
below its whole work, and on one stopped by a panic in a step.

The engagement point is tested through the public interface, without a clock, since the coordinator's work before
engagement is the same on every run: an immediate walk engages before its coordinator charges any work, and a
threshold of one work only after its first charge; an engaged walk records work at or past its threshold; a threshold
equal to a recorded engagement's work engages there, and one past it engages later; a walk whose whole work lies below
its threshold never engages; and a leaf query that reaches the threshold engages the walk before its step ends, earlier
than the same threshold under `QueryDivision::Never`; and the same walk engages after the same work whether the thread
that pulls it is named `main` or not. The default threshold is the engagement work per configured worker, and a walk
under `Engagement::Never` reports no threshold.

## Measurement and acceptance

### Builds

| Build | Source | Role |
|---|---|---|
| P | the implementation's parent | the eager walk, the baseline |
| I | the implementation | the default, `T = w × k` |
| I-imm | I with the default's constant set to zero | engaging at once, as `Immediate` |
| I-never | I with the default given no threshold | never engaging, as `Never` |

I-imm and I-never are local measurement builds that change only the default's threshold; they are never merged and add
no flag, feature or workflow. Every build is a release build of the CLI with the front profile, each in its own target
directory, and each binary's SHA-256 is recorded.

### Protocol for every timed comparison

- **A quiet host:** load below 2 for the 120 s before; no build or other measurement running; `fseventsd` below 5% CPU;
  `caffeinate`.
- **Worker counts.** `w` workers are `w` region workers. The solve command keeps one of its threads for the
  coordinating caller and runs the scalar walk when fewer than two remain, so a cell at `w` workers passes
  `--threads w+1` (`--threads 2` runs the scalar walk, not two workers), and a sample is used only if its record's
  `configured` equals `w`; one worker is `--threads 1`, the scalar walk.
- **The instrument.** M5, the acceptance, times the invocation's wall time with hyperfine,
  `solve CELL --all --backend cpu --threads w+1 --json --stats`. M1, M2 and M3 measure effects of a few tens of
  microseconds that a whole invocation's start and exit noise buries, so each run is still a fresh process (the first
  thread creation is paid as the CLI pays it) but the measured quantity is `statistics.phase_timings.driver_elapsed_ns`
  from the same invocation, with wall time recorded beside it.
- **Blocks.** Eight block pairs in ABBA order, each block `R` runs (hyperfine `-N --warmup 20 --runs R` for M5, and a
  small runner that records the driver's time in the same order for M1–M3).
- **The statistic.** For block pair i, `d_i` is the mean of B's runs minus the mean of A's. The estimate is the mean of
  the eight `d_i`, with interval `Δ̂ ± t × s_d / √8` (Student, 7 degrees of freedom). The block is the unit, where drift
  lives; ABBA cancels linear drift within each quartet, and drift that remains widens the interval, so no comparison is
  discarded or re-run on its spread. The median of per-run differences is reported without a criterion.
- **The error budget.** The acceptance judges 42 comparisons: M5's 30 (15 cells at 2 and 14 workers), M1's 8 (two cells
  at four worker counts) and M3's 4 (two cells at two worker counts), under one familywise budget of 5% (Bonferroni):
  `α_c = 0.05/42 ≈ 0.00119`, one-sided for M3 and M5 with `t = 4.636`, two-sided for M1's band with `t = 5.247` on
  each side. A correct implementation, one whose criteria's premises hold, then fails by sampling alone with probability
  at most 5%.
- **Sizing `R`.** With `SE = √((σ_A² + σ_B²) / (8R))`, a criterion whose premise holds with margin m fails with
  probability `E[Φ(t·S − m/SE)]`, where `S = √(χ²₇/7)` is the interval's realized width in standard errors. The target
  is `SE ≤ m / δ*`, where `δ*` solves `E[Φ(t·S − δ*)] = α_c`: 9.517 one-sided and 10.940 for each side of M1's band,
  computed by numerical integration over the χ²₇ density. `R` is the smallest value of at least 20 that meets it.
- **The cap.** 2,500 runs per block. A comparison whose required `R` exceeds it is declared before any run as reported,
  not judged, and brought to the maintainers; `α_c`, `t` and the targets are then recomputed over the comparisons that
  remain.
- **The pilot**, before M1, M2, M3 and M5: for every comparison, the A arm in two blocks of `R_0` runs (200 on small
  cells, 50 on long ones); `σ_A` pooled, `σ_B = σ_A` for sizing; `R` computed and the declarations made; all of it
  recorded. Its runs are not reused.
- **Families.** Every run's answer family is checked equal across builds and to the scalar walk's.

For illustration, at the provisional figures and a driver-time spread of 0.05 ms, M1's band needs about 1,169 runs per
block at two workers and 24 at fourteen, and M3 about 566. At the whole-invocation spread of 0.15 ms, M1 at two and four
workers and M3 would exceed the cap, which is why M1–M3 read the driver's time.

### M1: the engagement cost and the estimator

On the attribution case and `scalability/prime-sieve.lp` (n = 30), A = I-never and B = I-imm at 2, 4,
8 and 14 workers, on the driver's time. The protocol's B-minus-A difference gives the positive engagement cost
`B̂(w)` with its interval per cell; each run's `spawn` receipt is recorded.
Per cell, a weighted least-squares fit through the origin gives `ĉ`; the documented `c` is the inverse-variance-weighted
mean of the two cells' `ĉ`; the fit `B(w) = a + w × c` is also made and its intercept reported with its interval,
without a criterion. **Criterion**, per cell and judged `w`: the two-sided interval of `B(w)` lies within
[0.8, 1.25] × `w × c`. That band is the practical test of an intercept: a fixed cost per engagement large enough to
matter moves `B(2)` out of its band first. The two cells' constants agree within 25%. If a worker count is declared
reported, the estimator is accepted on the judged counts provided 8 and 14 workers are among them on both cells.

**The rate.** The threshold is work, so `k = c × r` also needs the coordinator's work rate `r`.
`scripts/engagement-rate.sh` runs I, a build of the implementation itself, on the 94 corpus cells and M5's cells
(`--batch correctness` and a `--case` for each of M5's cells with its constants) at 2, 8 and 14 workers, five rounds on
the quiet host, with `--stats`; each run's record gives the coordinator's work, its walking time and their ratio, the
walk's rate. A walk counts when its run exhausted the search with the workers asked for and the coordinator's work
reached half the threshold: an engaged walk gives its rate up to engagement, and a walk far below the threshold says
nothing about where engagement falls. Each program's rate is the median of its counted walks, and the statistic is over
programs, not walks: per worker count, the median of the programs' rates with their quartiles and extremes, and for each
program the threshold per worker its rate implies, `c` times its rate. A median over walks hides the programs far from
it, which the default engages much earlier or later than `w × c`; the procedure lists each program whose threshold in
force lies outside 0.8 to 1.25 times its implied one, reported, not judged. Per-step timing under `--stats` slows the
walk and charges no work, so `r`, and with it `k`, errs low. `k = c × r`, with `r` the median of all the programs'
rates at the three worker counts and rounded to two significant figures, replaces the constant in force when the
constant lies outside 0.8 to 1.25 times it, and the records of the cost and the rate are replaced with M1's figures.
The rate's run of 16 December 2026 gave 3,200, and 2,600 to 3,400 by worker count, so 3,000 stays; the cost is not yet
measured.

### M2: the two-worker point

Reproduce it on the attribution case with P: A = four workers, B = two, on the driver's time, one-sided with margin
`B̂(2)/2`. If the interval's upper end lies below the margin, the earlier point was drift; record it and close. If the
lower end lies above it, separate engagement (I-imm − I-never at two workers) from structure (I-never at two workers −
I at one), and if engagement holds it, profile two workers against four (thread creation, the first spawn, the idle
wait's interplay) and record whether it is a real fixed cost or an explained exception. Otherwise M2 is inconclusive,
and M1's two-worker band is reported, not judged. M2 diagnoses rather than judges, so it is outside the familywise
budget, at the same per-comparison confidence.

### M3: the residual

I-never at 2 and 14 workers against I at one worker, on both M1 cells, on the driver's time. **Criterion:** the upper
end of the residual's one-sided interval is below `B̂(2)/2`, for a premise of at most `B̂(2)/4`. M3's arms run with
`--stats`, which charges the coordinator's per-step timing, so the timed residual bounds from above what an invocation
without `--stats` pays; a failure is re-measured without `--stats`, by wall time, and reported.

### M4: reach

With I at 2 and 14 workers, 50 runs per cell, record the walk's `engagement` for every named cell and classify each
(cell, w) from it: N, never engages (`not_begun` or `unengaged`), or E, engages (`engaged`). The coordinator's work
before engagement is the same on every run, so a cell whose class or recorded work differs between runs is a fault,
reported and investigated. Per-step timing charges no work and moves no cell. I's own records on the acceptance runs
confirm the classes. I-never's `Unengaged { elapsed, walking, work }` on the same cells explains a class and does not
decide it: a walk whose whole work reaches `T(w)` still ends without engaging when its last step resolves the frontier,
since the walk checks for a resolved frontier before it asks the threshold. The share of class N walks whose `elapsed`
reaches `w × c`, walks the delay of wall time engaged through the caller's time, is reported, not judged.

### M5: acceptance

**Cells**, families checked against the scalar walk. Small: `scenarios/shortest-path/variant-01/01-basic.lp` and its
task-allocation and traveling-salesman counterparts, `scenarios/equality-generalized-tsp/01-basic.lp`,
`scalability/pigeonhole.lp` (h = 5 and 7),
`scalability/subset-sum.lp` (n = 12) and `scalability/prime-sieve.lp` (n = 30), at 2 and 14 workers and at 1 for
reference. Long: `scalability/n-queens.lp` (n = 8, 9, 10), `scalability/mastermind.lp` (6 and 8 colours),
`standalone/n-queens/variant-02.lp` and `scenarios/task-allocation/variant-04/05-larger-mix.lp`, at 2 and 14 workers.

**Accept when**, for every cell at 2 and 14 workers, against P:

- **class N:** the lower bound of `wall(P) − wall(I)` is above zero and its estimate is at least half of `B̂(w)`;
- **class E:** the upper bound of `wall(I) − wall(P)` is at most the median `walking` before engagement in I's
  records plus 1% of `wall(P)`;
- M1's criterion holds at every judged worker count on both cells, and the cells agree;
- M2 is explained, and M3's criterion holds;
- answer families are identical everywhere.

A comparison declared reported is given with its interval and brought to the maintainers. System time is reported per
cell without a criterion.

### M6 and the reports

**M6, the filtered route.** `standalone/n-queens/variant-01.lp` with `--grounder lazy --all`, which installs the region
filter, with P and I at 2 and 14 workers: the filter's preparations are at most 1 on runs that did not engage and at
most `w + 1` on runs that did; families are identical; constraint receipts and wall time are reported beside P's.

**Reports.** The high-resolution corpus campaign and the scoreboard, at 1 and 14 workers, with reach per class (walks
that never began, stayed unengaged and engaged) and margins against clingo, as a report. At the branch head, against
clingo 5.8.2 at fourteen workers, zetesis is faster on 73 of 94 corpus cells (69 clearly, 16 clear losses, geometric
mean ratio 0.874), against 59 (36 clearly, 22 clear losses, 0.944) at the checkpoint before this change; the head also
carries other changes, and the one-worker standing moved little (73 of 94 against 75).

**Records.** Every measurement keeps its commands, each build's source revision and SHA-256, the cases' SHA-256s, the
host's load at start and end, and the pilot's figures and declarations. M1's figures also go to the repository's
observation records, the engagement cost and the coordinator's work rate.

## Alternatives

- **A thread-0 first phase,** worker 0 started at the first proposal and the rest at engagement. It overlaps the
  caller's per-model work from the start, but every walk starts at least one thread, and it adds two concurrency
  transitions with their own termination argument.
- **One lifecycle value owning the coordinator's state.** The record had no home after the walk ended, and the teardown
  was stated per phase instead of per owned resource. Kept apart instead.
- **The coordinator continuing as worker 0 after engagement.** It saves one spawn but gives the coordinator two roles at
  once, with a termination condition spanning both.
- **Building the coordinator's checker per pull.** It breaks the `ConstraintRefuter` retention contract and, on the hybrid
  route, repeats a charged preparation per model.
- **Holding the filter in its own `Arc`,** or **handing the coordinator's checker to worker 0.** The first keeps
  `Arc::get_mut` available, which nothing needs, at the cost of a second lifetime in the step; the second needs the
  checker's borrow re-anchored on the worker's clone, which means rebuilding it.
- **A delay of wall time,** the first form of this design: the workers started once the walk had run for
  `D = w × c` since it began, the caller's time between pulls included, and the coordinator's query was published once
  the deadline had passed. It was replaced because the decision read the clock: where a walk engaged depended on the
  host's speed and load (on a shared host, one program's walk engaged on 26 of 30 runs in one session and on 9 of 30 in
  another), a test could place engagement only through the clock, and a small walk was carried past the delay by its
  caller's per-model work into an engagement that paid its start for little. What the delay had, and the threshold
  gives up, is the overlap of the workers with the caller's work per model.
- **Counting steps or narrowings** in place of work. The cost of one step grows with the theory by orders of
  magnitude, so a fixed count would engage the walks of small theories early and of large ones late.
- **The shared allowance's grants as the unit.** A grant, 16,384 work, is coarser than the whole threshold below six
  workers.
- **Never as an unreachable threshold,** `AfterWork(u64::MAX)`, as `After(Duration::MAX)` was before. A reader must
  know the convention, and the walk still tests a threshold it cannot reach; `Engagement::Never` states it.
- **A run-time probe of `B`,** or **a process-wide cache of the measured cost.** The probe costs about one worker's
  start on every invocation; the cache couples walks process-wide, and is deferred.
- **Keying engagement on frontier width.** A depth-first split always leaves a sibling queued, so it starts threads on
  the early splits of small walks.
- **A fixed threshold unrelated to the start cost, fewer workers by program size, or deferring the Rayon pools.** A
  constant without a cost argument; a heuristic about parallelism; no maintained invocation reaches the pools.
- **A significance test on M1's intercept.** It passes on imprecise data and fails on precise data; the band judged
  with intervals replaces it.
- **Whole-invocation timing for M1–M3.** Its noise needs about ten thousand runs per block for the two-worker band.
- **A seam through the clock.** Every clock read would go through it, the record's included, and a test would have to
  count reads to place a step. The threshold reads no clock; the crate-internal predicate of `propose_with` places
  engagement between chosen steps, and the public tests place it by work.
- **Discarding and re-running drifted comparisons.** It would discard about half of drift-free comparisons; intervals
  built from block-pair differences replace it.

## Decisions

1. The per-worker engagement work `k` is a documented constant, the product of two measurement records in the
   repository, the engagement cost `c` and the coordinator's work rate `r`, and the threshold in force is reported with
   every walk.
2. The public API gains `Engagement` and `StableModels::with_region_workers_engaging`, and the region statistics gain
   the workers record.
3. The walk is coordinator-first: the calling thread walks until its charged work reaches the threshold, then the
   workers start.
4. Withdrawn: the caller's time between pulls counted toward the delay. It does not count toward the threshold; what
   that gives up and gains is stated with the rule.
5. The corpus standing against clingo is a report, with reach and margins per class; M5's per-cell criteria decide
   acceptance.
6. If `B(w) = w × c` fails its band, `a + w × c`, with both constants in one record, and so `T = (a + w × c) × r`, is
   adopted only for a fixed cost M2 attributes to engagement and M1's bands confirm at 8 and 14 workers; otherwise, or
   if the two cells disagree, the estimator is redesigned.
7. The record is named for engagement: `engagement: RegionWalkEngagement` with `NotBegun`, `Unengaged` and `Engaged`,
   the last two with the coordinator's settled `work`, and `engagement_work: Option<u64>`; `Engagement`,
   `RegionWalkEngagement`, `RegionWorkerStatistics` and `RegionSearchStatistics` are `#[non_exhaustive]`.
8. Work decides engagement: the coordinator's charged search work on the walk's own account, observed between steps
   and before each narrowing of a leaf query, so a step or a narrowing in progress can postpone engagement. No clock is
   read on the path to the decision; clock reads only report. Completion-time overhead is measured by M5, not
   guaranteed by the threshold alone.
9. A worker's subset query is published by its worker's charged search work: `k` since the query's first ask, while
   another worker waits idle.

## Open review items

1. Revise the statements the coordinator phase made false, which still say the workers start at the first proposal or
   that only workers step regions: three in `ferraris.rs`, five in `parallel_regions.rs`, one in
   `crates/zetesis-stable/tests/integration/parallel_regions.rs` and one in `docs/book/rust/parallel.md`; then sweep the
   remaining worker-only statements.
2. Parameterize the route tests over `Immediate` and `Never` and assert the route each takes, including `NotBegun`.
3. Loop the copied retention tests over the scalar and coordinator routes, retaining each route's teardown contract.
4. Run M1's cost, M2–M6 and the reports in a quiet window, and replace the cost's record with M1's figures. M1's rate
   was run on 16 December 2026 and kept the constant.
