# Account for native work before publication

[NativeWorkControl](../Zetesis/NativeWorkControl.lean) separates admitted work
from its eventual publication. A finite list represents operation occurrences;
an occurrence may carry its index so equal payloads can receive different
control decisions. `run` stops before the first refused operation.
`typed_prefix_contract` proves an exact ordered performed/pending partition,
`charged = imported + performed.length`, and successful typed admission for each
performed occurrence. The admission function and `AtomicWork` describe one
logical admission, not two Rust debits. Uncharged control polls and payload-copy
steps are outside this unit trace.

[NativePublication](../Zetesis/NativePublication.lean) permits just two preparatory
writes: append an arena value or append a private replacement-table identity.
Neither changes the old visible values or retained open owner. Induction derives
an append-only arena; `aborted_prefix_restores` truncates any prepared prefix and
discards private membership to recover the original logical state.
`stopped_attempt_preserves_owner_and_receipt` combines that rollback with the
nonrefundable performed-work receipt. On commit,
`publication_preserves_old_identity` preserves lookup in the old prefix.

Logical rollback does not shrink allocation capacity. Correct replacement-table
lookup, complete remapping, new-value ordering and faithful Rust staging remain
separate obligations. The model excludes panic/unwind and does not prove latency
for allocation, locking, hashing or a user comparator.

## Derive the fixed comparison reservation

The comparison proof uses returning-comparator traces, allowing either Boolean
result at every comparison and allowing a trace to end early. It does not need
sortedness to bound work and does not establish sorting correctness.

1. [NativeSortPrimitives](../Zetesis/NativeSortPrimitives.lean) proves that each
   binary-insertion interval halves to fit the preceding binary capacity.
   `binary_bound` bounds every completed or interrupted search. `merge_bound`
   counts one consumed input occurrence per returned comparison.
2. [NativeSortChunks](../Zetesis/NativeSortChunks.lean) constructs actual chunk
   sizes by removing `min(width, remaining)`. The sizes sum to the original
   population, including the partial final chunk. Summing the primitive bound
   derives at most one population's comparisons per merge pass.
3. [LogDepth](../Zetesis/LogDepth.lean) defines `ceilLog` and proves that
   `ceilLog(n) ≤ d` exactly when `n ≤ 2^d`. Thus a doubling pass of width `2^e`
   is active exactly when `e < ceilLog(n)`.
4. [NativeSortSchedule](../Zetesis/NativeSortSchedule.lean) composes RUN16
   insertion, at most six local merge passes inside each BLOCK1024 partition,
   and the subsequent global passes. The depth identity
   `min(4,d) + min(6,d-4) + (d-10) = d` derives
   `sortCost ≤ n * ceilLog(n)`. `sortCost_within_reservation` then gives the
   executable ceiling: zero for n < 2, otherwise `n * (ceilLog(n) + 1)`.

No hypothesis supplies the final comparison bound. `ReturnsSchedule` states the
remaining executable correspondence: the reported count is the sum of returning
comparison events in the modeled structural tasks. Earlier refusal gives empty
traces to unentered primitives; already started parallel tasks retain their own
returned prefixes. The sum includes them before settlement. Worker count does
not enter the mathematical schedule; equality of successful Rust receipts across
pool sizes still requires correct task geometry and comparator behavior.
Interrupted receipts need not be equal across schedules.

[NativeSortWordSpec](../Zetesis/NativeSortWordSpec.lean) keeps machine arithmetic
explicit. `LeadingZerosSpec` states the standard nonzero-word primitive contract;
`leading_zeros_gives_depth` derives the significant-bit expression used by Rust.
`ReceiptRoom` includes the imported receipt plus the full reservation, and
`returned_comparisons_fit_word` bounds imported plus actual work. Neither theorem
verifies the Rust builtin, conversions, checked multiplication or slice bounds.
The machine-room claim concerns the checked interner path. It does not establish
finite-width safety for the raw generic sort on arbitrary zero-sized inputs.

## Locate the executable boundaries

`zetesis_core::intern`'s controlled insertion admits each hash, probe, comparison
or identity write before that operation begins. Its serial sort requests each
comparison separately. The bounded parallel sort admits its conservative maximum
through `Meter::bounded`, joins all started tasks and settles their actual
returned counts, including typed failure. `reserved_attempt_settles_actual`
composes the existing `WorkPermits` conservation laws once actual work is within
the grant; the schedule theorem supplies the comparison case of that premise.
The canonical hash presort retains its existing zero native-comparison tariff
and control polls; the content-order pass owns the comparison charge.

Controlled freeze prepares replacement membership privately, restores arena
lengths and open ownership after a typed failure, and installs the completed
generation only after the final fallible boundary. A started identity write
retains its charge even when a later payload-copy poll stops. Copies poll in
bounded element spans but are not additional logical work units. The source
head-key adapter's previously prepaid insertion tariff is not charged again.

The Rust-to-model obligations are the actual call order, fixed run/block
partition, low/high interval update, consuming merge, complete joined counts,
checked receipt room and transactional owner restoration. Tests and source
review address those obligations; these laws do not formally verify Rust,
hash-table internals, retained capacities, RSS or the complete solver.
