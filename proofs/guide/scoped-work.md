# One work receipt under an optional source ceiling

[ScopedWork](../Zetesis/ScopedWork.lean) models one cumulative account with
`charged` work and its current `admitted` grant. A source adds an absolute
ceiling; it does not create another performed-work counter. The model composes
[AtomicWork](../Zetesis/AtomicWork.lean) admission with
[WorkPermits](../Zetesis/WorkPermits.lean) partition laws.

## Premises and derived receipts

`Account.Owned` means charged≤admitted. `DemandFits` checks the complete request
against min(admitted, source ceiling); `demand_fits_iff` derives that the same
increment fits both bounds. `ActualWithin` requires a completed kernel's actual
work to fit its admitted maximum. From these two local premises,
`performed_prefix` derives global ownership and a source-bounded performed step.
`prefix_trans` composes completed steps; no premise assumes the final settlement
equality.

`RecordedPrefix before after ceiling` means before≤after≤ceiling. Given the
source end before+remaining, `settlement_exact` proves both

```text
(after − before) + newRemaining = remaining
after + newRemaining = before + remaining.
```

`nested_suffix` handles an inner scope entered later: the outer receipt is its
earlier prefix plus the inner suffix. Both are differences of the same final
global count. They do not perform another global debit.

## Restoration and refusal ownership

`enter` changes only the active cap. `leave` restores the previous cap over the
**current** account, including valid intervening grants, rather than restoring
an entry snapshot. `leave_preserves_current` and `leave_preserves_partition`
retain that count, grant and unused partition. These explicit mathematical
transitions do not prove Rust guard execution or quota callbacks.

`select` chooses the tighter enclosing cap; equal ceilings belong to the inner
scope. Logical owner labels distinguish lexical scopes, not runtime identities.
`WordRoom` states that the complete demand fits the word maximum. The modeled
boundary checks this before optional exhaustion; `overflow_is_global` preserves
a global representability refusal even when a source cap is also exceeded.

`finish_decline_iff` permits optional decline exactly for the owning marked
source failure. Global/unmarked work refusal, a foreign source refusal and
external control/caller failure remain errors. `zero_source` proves the pure
zero-allowance branch is independent of the operation result; whether Rust
actually skips its callback remains an implementation obligation.

## Executable scope

The correspondence target is `Meter::within`: keep the same Meter in its
callback, retain existing control observations, settle returned performed
prefixes, and restore the current global grant. The Minimized owner uses that
scope for discovery and fresh probes, then spends the remaining source allowance
through existing retention after the scope. Source-class identity, publication,
exact Rust arithmetic and temporary-owner observations need their own review
and tests.

These laws do not verify Rust, cancellation latency or solver liveness. An
unwound bounded kernel supplies no complete reusable receipt; neither settlement
nor refund is fabricated for it. The model introduces no byte allowance and
proves neither a complete temporary allocation inventory nor layout/performance
cost. The manual's [correspondence boundary](../../docs/book/lean/correspondence.md)
keeps those obligations separate.
