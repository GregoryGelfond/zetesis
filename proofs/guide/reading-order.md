# Reading order: from the definition up

This page gives one order in which to read the proof library, and the forms in
which the library states that an interpretation is an answer set. It assumes a
reader who knows answer set programming and the reduct; it explains no Lean.
The [reading guide](README.md) answers single questions, and
[theorems.json](../theorems.json) lists every theorem with its file and line.

## The definition

An interpretation `M` is an answer set of a theory `T`, a finite list of
propositional formulas, when `M` satisfies every formula of `T` and no proper
subset of `M` satisfies the reduct of `T` relative to `M`. The reduct of a
formula replaces each maximal subformula that `M` does not satisfy by falsum.
The reduct is that of Ferraris, *Answer Sets for Propositional Theories* (2005),
and form 1 below is the definition as that paper states it. In Lean the
definition is `Ferraris.Stable M T`, in [Ferraris](../Zetesis/Ferraris.lean);
its name is `Stable` at present.

A rule `h ← b, not c, not not d` is the formula `b ∧ ¬c ∧ ¬¬d → h`, and a
constraint has falsum for its head. The library also defines the answer sets of
a program `P` of such rules directly, as `Semantics.Stable P M`: `M` is a
minimal set that is closed under the rules of the reduct of `P` relative to `M`
and satisfies its constraints. Form 2 below proves that the two definitions
agree.

## The equal forms

Each form is a theorem that states an equivalence: with the definition, or
for a program of rules with `Semantics.Stable`. A form for a class of programs
holds under the premises its theorem states.

| | An answer set is | For | Theorem | Source |
| --- | --- | --- | --- | --- |
| 1 | a minimal model of the reduct | every theory | `Zetesis.Ferraris.stable_iff_minimal_reduct` | Ferraris (2005) |
| 2 | a minimal set that is closed under the rules of the reduct and satisfies its constraints | programs of rules | `Zetesis.NormalFerraris.answer_set_iff` | Gelfond and Lifschitz, *The Stable Model Semantics for Logic Programming* (1988) |
| 3 | the least set closed under the rules of the reduct, when it satisfies the constraints | programs of rules | `Zetesis.Semantics.stable_iff_gamma`; from the definition for formulas, `Zetesis.NormalFerraris.ferraris_answer_set_iff_closure` | Gelfond and Lifschitz (1988) |
| 4 | the least set closed under the rules of the reduct relative to a seed, when the seed is that set restricted to the atoms under `not` and the constraints hold | programs of rules | `Zetesis.Semantics.stable_iff_exists_seed`; as a finite test, `Zetesis.FiniteClosure.stable_iff_accepted_seed` | |
| 5 | the least set closed under the producers, when it satisfies the constraints | positive theories with atomic heads | `Zetesis.PositiveTheory.stable_iff_least_constraints`; with arbitrary constraints, `Zetesis.ConstrainedPositive.stable_iff_frozen_least` | van Emden and Kowalski, *The Semantics of Predicate Logic as a Programming Language* (1976) |
| 6 | a model in which every atom has a rule with that head and a true body | programs with a rank that every positive dependency lowers | `Zetesis.TightPlans.stable_iff_ranked_support` | Fages, *Consistency of Clark's Completion and Existence of Stable Models* (1994) |
| 7 | the result of evaluating the strata in order, when it satisfies the constraints | stratified programs; with one pass for each rank, programs whose every dependency lowers the rank | `Zetesis.StratifiedEvaluation.answer_set_iff`; `Zetesis.AcyclicEvaluation.answer_set_iff` | Apt, Blair and Walker, *Towards a Theory of Declarative Knowledge* (1988) |
| 8 | a model for which a complete search of its proper subsets finds no model of the reduct | every theory | `Zetesis.ReductRegions.stable_iff_no_countermodel` | |
| 9 | an answer set of the base theory, extended by the consequences of the added definitions | a theory extended by positive definitions of new atoms | `Zetesis.TerminalDefinitions.stable_iff` | |
| 10 | a candidate that a finite check accepts | theories stored as a finite table of formulas | `Zetesis.FiniteMembership.check_iff_answer_set` | |

## The chapters

Read the chapters in order. Each chapter says what it adds and lists its
modules; every module of the library is in exactly one chapter. A module may
import a module of a later chapter: the order is the order of the subject, not
of the imports.

### 1. Sets and operators

A set of atoms is a predicate on atoms. A monotone operator on sets has a least
closed set, which is the intersection of its closed sets.

[Core](../Zetesis/Core.lean), [Transformers](../Zetesis/Transformers.lean).

### 2. The definition

Formulas, satisfaction, the reduct and the answer set of a theory. The reduct
can be evaluated without being built, by masking each subformula with its truth
in the candidate. A doubly negated formula is frozen at its truth in the
candidate.

[Ferraris](../Zetesis/Ferraris.lean),
[FerrarisMask](../Zetesis/FerrarisMask.lean),
[ParametricReduct](../Zetesis/ParametricReduct.lean),
[FerrarisGuards](../Zetesis/FerrarisGuards.lean),
[RuleFactorization](../Zetesis/RuleFactorization.lean).

### 3. Programs of rules

The rule, the consequence operator of the reduct and its least set `Gamma`; the
agreement with chapter 2; positive theories; strong negation as a second atom
for each atom.

[Semantics](../Zetesis/Semantics.lean), [Iteration](../Zetesis/Iteration.lean),
[FiniteClosure](../Zetesis/FiniteClosure.lean),
[NormalFerraris](../Zetesis/NormalFerraris.lean),
[PositiveTheory](../Zetesis/PositiveTheory.lean),
[ConstrainedPositive](../Zetesis/ConstrainedPositive.lean),
[StrongNegation](../Zetesis/StrongNegation.lean),
[Examples](../Zetesis/Examples.lean),
[Examples/Choices](../Zetesis/Examples/Choices.lean).

### 4. Equal forms for classes of programs

Programs for which a cheaper test decides membership: a rank on positive
dependencies, strata, and definitions added to a theory; and the exact check
that completes the test of support where it fails.

[TightPlans](../Zetesis/TightPlans.lean),
[TightBodyRecognition](../Zetesis/TightBodyRecognition.lean),
[TightEvaluation](../Zetesis/TightEvaluation.lean),
[ShiftedSupport](../Zetesis/ShiftedSupport.lean),
[CertifiedExecution](../Zetesis/CertifiedExecution.lean),
[StratifiedEvaluation](../Zetesis/StratifiedEvaluation.lean),
[AcyclicEvaluation](../Zetesis/AcyclicEvaluation.lean),
[TerminalDefinitions](../Zetesis/TerminalDefinitions.lean).

### 5. The search

A region is a set of candidates between a lower and an upper bound. A coverage
tree splits a region until each leaf is decided, so a complete tree gives
exactly the answer sets of its root; the same tree over the subsets of a
candidate decides its membership. Narrowing removes from a region only
candidates that are not answer sets. The algebra states narrowing as the closure
of a family of subjects. A complete search establishes the world view.

[Search](../Zetesis/Search.lean), [Frontier](../Zetesis/Frontier.lean),
[Bounds](../Zetesis/Bounds.lean), [RegionBounds](../Zetesis/RegionBounds.lean),
[GateRestrictions](../Zetesis/GateRestrictions.lean),
[FormulaBounds](../Zetesis/FormulaBounds.lean),
[FormulaChains](../Zetesis/FormulaChains.lean),
[AssociativeWitnesses](../Zetesis/AssociativeWitnesses.lean),
[FormulaRegions](../Zetesis/FormulaRegions.lean),
[RegionalOriginal](../Zetesis/RegionalOriginal.lean),
[DomainContraction](../Zetesis/DomainContraction.lean),
[StreamedConstraints](../Zetesis/StreamedConstraints.lean),
[StreamedRegions](../Zetesis/StreamedRegions.lean),
[StreamedConsequences](../Zetesis/StreamedConsequences.lean),
[StreamedSubjects](../Zetesis/StreamedSubjects.lean),
[ReductRegions](../Zetesis/ReductRegions.lean),
[InnerQuery](../Zetesis/InnerQuery.lean),
[QueryCompaction](../Zetesis/QueryCompaction.lean),
[Propagation](../Zetesis/Propagation.lean),
[GateProjection](../Zetesis/GateProjection.lean),
[IndexedCandidates](../Zetesis/IndexedCandidates.lean),
[Events](../Zetesis/Events.lean), [AxisFolds](../Zetesis/AxisFolds.lean),
[Algebra](../Zetesis/Algebra.lean),
[CandidateCursor](../Zetesis/CandidateCursor.lean),
[BatchAccounting](../Zetesis/BatchAccounting.lean),
[Outcomes](../Zetesis/Outcomes.lean), [WorldViews](../Zetesis/WorldViews.lean).

### 6. Consequences that are kept

What holds in every answer set of a region and may be kept for later regions: an
atom of an answer set has a supporting rule; a set closed under the possible
producers contains every answer set; a row states that its outputs hold where
its conditions hold; a refutation has the decisions it used as its reason; a
model of the reduct found for one candidate may refute another.

[DisjunctiveSupport](../Zetesis/DisjunctiveSupport.lean),
[ExternalSupport](../Zetesis/ExternalSupport.lean),
[SupportTransposition](../Zetesis/SupportTransposition.lean),
[PossibleFoundedness](../Zetesis/PossibleFoundedness.lean),
[PossibleFoundednessPublication](../Zetesis/PossibleFoundednessPublication.lean),
[SourceSupport](../Zetesis/SourceSupport.lean),
[NormalSupport](../Zetesis/NormalSupport.lean),
[StableProducerKnowledge](../Zetesis/StableProducerKnowledge.lean),
[RegionalProducer](../Zetesis/RegionalProducer.lean),
[LearnedRegions](../Zetesis/LearnedRegions.lean),
[AlgebraicRows](../Zetesis/AlgebraicRows.lean),
[LeafRefinement](../Zetesis/LeafRefinement.lean),
[ReasonSoundness](../Zetesis/ReasonSoundness.lean),
[UsedBooleanReasons](../Zetesis/UsedBooleanReasons.lean),
[UsedIntervalReasons](../Zetesis/UsedIntervalReasons.lean),
[UsedThresholdReasons](../Zetesis/UsedThresholdReasons.lean),
[UsedPossibleSums](../Zetesis/UsedPossibleSums.lean),
[UsedClassicalProjection](../Zetesis/UsedClassicalProjection.lean),
[UsedRankingProjection](../Zetesis/UsedRankingProjection.lean),
[UsedNeutralInitialization](../Zetesis/UsedNeutralInitialization.lean),
[UsedReplayEligibility](../Zetesis/UsedReplayEligibility.lean),
[Feedback](../Zetesis/Feedback.lean),
[CountermodelReuse](../Zetesis/CountermodelReuse.lean),
[CountermodelReplay](../Zetesis/CountermodelReplay.lean),
[NumericWitnessReplay](../Zetesis/NumericWitnessReplay.lean),
[CheckedSignedReplay](../Zetesis/CheckedSignedReplay.lean).

### 7. Aggregates, choices and optimization

The constructs beyond the rule of chapter 3, each as a formula with its reduct:
heads with negation, conditions and disjunction; conditional literals in bodies;
choices and their bounds; aggregates in bodies and in heads; weighted
thresholds; minima and maxima; and the order that an objective puts on answer
sets.

[NegativeHeads](../Zetesis/NegativeHeads.lean),
[SingletonHeads](../Zetesis/SingletonHeads.lean),
[BooleanHeads](../Zetesis/BooleanHeads.lean),
[TrueHeads](../Zetesis/TrueHeads.lean),
[ConditionalHeads](../Zetesis/ConditionalHeads.lean),
[ConditionalHeadSupport](../Zetesis/ConditionalHeadSupport.lean),
[UniversalConditionals](../Zetesis/UniversalConditionals.lean),
[ConsequentAlternatives](../Zetesis/ConsequentAlternatives.lean),
[ProjectedConditionals](../Zetesis/ProjectedConditionals.lean),
[ConditionalConsumers](../Zetesis/ConditionalConsumers.lean),
[OuterNegativeConsumers](../Zetesis/OuterNegativeConsumers.lean),
[ChoiceIntervals](../Zetesis/ChoiceIntervals.lean),
[ChoiceConsumers](../Zetesis/ChoiceConsumers.lean),
[OuterRanges](../Zetesis/OuterRanges.lean),
[PartitionCapacities](../Zetesis/PartitionCapacities.lean),
[PairwiseExclusions](../Zetesis/PairwiseExclusions.lean),
[GroupedExclusionCoverage](../Zetesis/GroupedExclusionCoverage.lean),
[GroupedWitnessExclusion](../Zetesis/GroupedWitnessExclusion.lean),
[AggregateReduct](../Zetesis/AggregateReduct.lean),
[AggregateAssignment](../Zetesis/AggregateAssignment.lean),
[AggregateDependencies](../Zetesis/AggregateDependencies.lean),
[AggregateOccurrenceReplay](../Zetesis/AggregateOccurrenceReplay.lean),
[AggregateConsumers](../Zetesis/AggregateConsumers.lean),
[AggregateBounds](../Zetesis/AggregateBounds.lean),
[AggregateInvariants](../Zetesis/AggregateInvariants.lean),
[AggregateRanges](../Zetesis/AggregateRanges.lean),
[AggregateBodyWitnesses](../Zetesis/AggregateBodyWitnesses.lean),
[SourceMeasures](../Zetesis/SourceMeasures.lean),
[OrderedBounds](../Zetesis/OrderedBounds.lean),
[CountHeads](../Zetesis/CountHeads.lean),
[CountEligibility](../Zetesis/CountEligibility.lean),
[NegativeEligibility](../Zetesis/NegativeEligibility.lean),
[HeadMeasures](../Zetesis/HeadMeasures.lean),
[CountHeadActivity](../Zetesis/CountHeadActivity.lean),
[WeightedHeadActivity](../Zetesis/WeightedHeadActivity.lean),
[ExtremumHeadActivity](../Zetesis/ExtremumHeadActivity.lean),
[BooleanHeadElements](../Zetesis/BooleanHeadElements.lean),
[SignedHeadElements](../Zetesis/SignedHeadElements.lean),
[OrderedHeadActivity](../Zetesis/OrderedHeadActivity.lean),
[HeadContributions](../Zetesis/HeadContributions.lean),
[Thresholds](../Zetesis/Thresholds.lean),
[ThresholdReduct](../Zetesis/ThresholdReduct.lean),
[ThresholdConnectives](../Zetesis/ThresholdConnectives.lean),
[ThresholdDivision](../Zetesis/ThresholdDivision.lean),
[ThresholdPrefixes](../Zetesis/ThresholdPrefixes.lean),
[ThresholdPropagation](../Zetesis/ThresholdPropagation.lean),
[ThresholdOccurrence](../Zetesis/ThresholdOccurrence.lean),
[ThresholdResidues](../Zetesis/ThresholdResidues.lean),
[ThresholdCapacity](../Zetesis/ThresholdCapacity.lean),
[ValueExtrema](../Zetesis/ValueExtrema.lean),
[ExtremumCandidates](../Zetesis/ExtremumCandidates.lean),
[ExtremumPresence](../Zetesis/ExtremumPresence.lean),
[RankedExtrema](../Zetesis/RankedExtrema.lean),
[OrdinalExtrema](../Zetesis/OrdinalExtrema.lean),
[Optimization](../Zetesis/Optimization.lean),
[ObjectiveBounds](../Zetesis/ObjectiveBounds.lean),
[ObjectiveDirections](../Zetesis/ObjectiveDirections.lean),
[ObjectiveValues](../Zetesis/ObjectiveValues.lean),
[ObjectivePriorities](../Zetesis/ObjectivePriorities.lean),
[ObjectiveTransport](../Zetesis/ObjectiveTransport.lean),
[ObjectiveConditions](../Zetesis/ObjectiveConditions.lean),
[ObjectiveConditionTable](../Zetesis/ObjectiveConditionTable.lean),
[ObjectiveEligibility](../Zetesis/ObjectiveEligibility.lean),
[ObjectiveProjection](../Zetesis/ObjectiveProjection.lean),
[SignedObjectiveBounds](../Zetesis/SignedObjectiveBounds.lean),
[RequiredChoiceCosts](../Zetesis/RequiredChoiceCosts.lean),
[ChoiceMinimumLayers](../Zetesis/ChoiceMinimumLayers.lean),
[StreamedOptimization](../Zetesis/StreamedOptimization.lean).

### 8. Variables and grounding

A rule with variables stands for its ground instances. These modules state when
a set of instances found by joins over the atoms derived so far is enough:
rounds that use only new atoms, work divided among workers, bindings and the
domains of variables, the values of terms and arithmetic, and the instances that
a grounder may simplify because an atom is in every answer set or in none.

[Lifted](../Zetesis/Lifted.lean), [LiftedBridge](../Zetesis/LiftedBridge.lean),
[RowSteps](../Zetesis/RowSteps.lean), [LazyRounds](../Zetesis/LazyRounds.lean),
[WorldMasks](../Zetesis/WorldMasks.lean),
[JoinFrames](../Zetesis/JoinFrames.lean),
[DeltaJoins](../Zetesis/DeltaJoins.lean),
[DeltaRounds](../Zetesis/DeltaRounds.lean),
[WitnessReplay](../Zetesis/WitnessReplay.lean),
[ParallelGrounding](../Zetesis/ParallelGrounding.lean),
[SingletonPrefix](../Zetesis/SingletonPrefix.lean),
[HeadKeyPublication](../Zetesis/HeadKeyPublication.lean),
[CyclicRows](../Zetesis/CyclicRows.lean),
[SelectedProducerComparisons](../Zetesis/SelectedProducerComparisons.lean),
[SourceActivityReuse](../Zetesis/SourceActivityReuse.lean),
[ProducerScheduling](../Zetesis/ProducerScheduling.lean),
[ComponentClosure](../Zetesis/ComponentClosure.lean),
[KeptCertificates](../Zetesis/KeptCertificates.lean),
[StructuralBindings](../Zetesis/StructuralBindings.lean),
[BindingScopes](../Zetesis/BindingScopes.lean),
[ConstructorPatterns](../Zetesis/ConstructorPatterns.lean),
[AtomKeys](../Zetesis/AtomKeys.lean),
[CanonicalTemplates](../Zetesis/CanonicalTemplates.lean),
[FiniteTables](../Zetesis/FiniteTables.lean),
[TableBindings](../Zetesis/TableBindings.lean),
[DomainBindings](../Zetesis/DomainBindings.lean),
[DomainProducers](../Zetesis/DomainProducers.lean),
[StructuredWitnesses](../Zetesis/StructuredWitnesses.lean),
[EvaluatedWitnesses](../Zetesis/EvaluatedWitnesses.lean),
[PositiveArguments](../Zetesis/PositiveArguments.lean),
[FiniteValues](../Zetesis/FiniteValues.lean),
[EvaluationPrefix](../Zetesis/EvaluationPrefix.lean),
[ScalarArithmetic](../Zetesis/ScalarArithmetic.lean),
[ArithmeticFamilies](../Zetesis/ArithmeticFamilies.lean),
[IntegerEnvelopes](../Zetesis/IntegerEnvelopes.lean),
[RemainderIntervals](../Zetesis/RemainderIntervals.lean),
[BoundedMultiples](../Zetesis/BoundedMultiples.lean),
[FiniteBindings](../Zetesis/FiniteBindings.lean),
[GroundGuards](../Zetesis/GroundGuards.lean),
[FinitePools](../Zetesis/FinitePools.lean),
[CertainAtoms](../Zetesis/CertainAtoms.lean),
[DecidedNegation](../Zetesis/DecidedNegation.lean),
[FactRejection](../Zetesis/FactRejection.lean),
[KeyedConstraints](../Zetesis/KeyedConstraints.lean),
[FixedWitnessConstraints](../Zetesis/FixedWitnessConstraints.lean).

### 9. What is shown of an answer set

What is shown of an answer set does not replace it: a record keeps the answer
set beside its display, so a complete family stays complete and two answer sets
with one display stay two records. The values of a shown term are those of its
bindings that the answer set enables; they are exactly the intended values when
the list of bindings holds exactly the valid bindings and each binding's list
holds exactly its values, and a binding solved from `value + offset = target`
has the one candidate `target - offset`, which is kept only inside its interval
and under its whole guard. Under a projection, answer sets with equal keys form
one class: the representatives kept, one for each new key, are members of the
selected family and carry exactly its keys, so each keeps what was established
for the members of that family, though they need not be the whole family; a
projection made before the optimal answer sets are selected can lose the
optimum.

[Observations](../Zetesis/Observations.lean),
[ObservationBindings](../Zetesis/ObservationBindings.lean),
[ProjectedAnswers](../Zetesis/ProjectedAnswers.lean).

### 10. Stored data and the correspondence with the solver

The forms in which the solver stores what the earlier chapters define, each with
the law that joins it to its meaning: formulas as a table of nodes, the finite
membership check over that table, interpretations as machine words, atoms and
relations as catalogs and columns, and the accounts of work and storage.

[DagSharing](../Zetesis/DagSharing.lean),
[ReductEvaluation](../Zetesis/ReductEvaluation.lean),
[IndexedEvaluation](../Zetesis/IndexedEvaluation.lean),
[TheoryAdmission](../Zetesis/TheoryAdmission.lean),
[FiniteMembership](../Zetesis/FiniteMembership.lean),
[SubsetCounter](../Zetesis/SubsetCounter.lean),
[CounterSearch](../Zetesis/CounterSearch.lean),
[OperandArena](../Zetesis/OperandArena.lean),
[OperandTable](../Zetesis/OperandTable.lean),
[MixedFormulaGraph](../Zetesis/MixedFormulaGraph.lean),
[SignedOriginal](../Zetesis/SignedOriginal.lean),
[AdjacencyRows](../Zetesis/AdjacencyRows.lean),
[DependencySchedule](../Zetesis/DependencySchedule.lean),
[ClauseValidation](../Zetesis/ClauseValidation.lean),
[PartitionedScan](../Zetesis/PartitionedScan.lean),
[BinaryWatch](../Zetesis/BinaryWatch.lean),
[TernaryWatch](../Zetesis/TernaryWatch.lean),
[PackedQueryLiterals](../Zetesis/PackedQueryLiterals.lean),
[PackedInterpretations](../Zetesis/PackedInterpretations.lean),
[PackedWordIterator](../Zetesis/PackedWordIterator.lean),
[PackedClosure](../Zetesis/PackedClosure.lean),
[PackedAcceptance](../Zetesis/PackedAcceptance.lean),
[PackedSubsets](../Zetesis/PackedSubsets.lean),
[PackedCounterSearch](../Zetesis/PackedCounterSearch.lean),
[AtomCatalogs](../Zetesis/AtomCatalogs.lean),
[CanonicalCatalog](../Zetesis/CanonicalCatalog.lean),
[ClosedCatalog](../Zetesis/ClosedCatalog.lean),
[ModelSelections](../Zetesis/ModelSelections.lean),
[SeedSelections](../Zetesis/SeedSelections.lean),
[CarrierCoordinates](../Zetesis/CarrierCoordinates.lean),
[GatePositions](../Zetesis/GatePositions.lean),
[OptionalIndex](../Zetesis/OptionalIndex.lean),
[ContentOrderInterning](../Zetesis/ContentOrderInterning.lean),
[ColumnRelations](../Zetesis/ColumnRelations.lean),
[CompactColumns](../Zetesis/CompactColumns.lean),
[RelationExtension](../Zetesis/RelationExtension.lean),
[OrderedNormalization](../Zetesis/OrderedNormalization.lean),
[OrderedProbes](../Zetesis/OrderedProbes.lean),
[SourceContributions](../Zetesis/SourceContributions.lean),
[GenerationMarks](../Zetesis/GenerationMarks.lean),
[UsedSpanPages](../Zetesis/UsedSpanPages.lean),
[AtomicWork](../Zetesis/AtomicWork.lean),
[WorkCharge](../Zetesis/WorkCharge.lean),
[WorkPermits](../Zetesis/WorkPermits.lean),
[ScopedWork](../Zetesis/ScopedWork.lean),
[ChargeCadence](../Zetesis/ChargeCadence.lean),
[BytePeak](../Zetesis/BytePeak.lean),
[StorageOwners](../Zetesis/StorageOwners.lean),
[SharedRowCharges](../Zetesis/SharedRowCharges.lean),
[OriginalRowCharges](../Zetesis/OriginalRowCharges.lean),
[NativeWorkControl](../Zetesis/NativeWorkControl.lean),
[NativePublication](../Zetesis/NativePublication.lean),
[LogDepth](../Zetesis/LogDepth.lean),
[NativeSortPrimitives](../Zetesis/NativeSortPrimitives.lean),
[NativeSortChunks](../Zetesis/NativeSortChunks.lean),
[NativeSortSchedule](../Zetesis/NativeSortSchedule.lean),
[NativeSortWordSpec](../Zetesis/NativeSortWordSpec.lean).
