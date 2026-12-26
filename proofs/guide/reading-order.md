# Reading order: from the definition up

This page gives one order in which to read the proof library, and the main
forms in which the library states that an interpretation is an answer set. It
assumes a reader who knows answer set programming and the reduct; it explains
no Lean. The [reading guide](README.md) answers single questions, and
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
holds under the premises its theorem states, and the column "For" gives them.
In that column `F` is any formula, a body `B` is as its row says, and `a` is an
atom. The table has the main forms. The index holds further equivalences, such
as `Zetesis.Ferraris.stable_iff_masked_minimality`.

| | An answer set is | For | Theorem | Source |
| --- | --- | --- | --- | --- |
| 1 | a minimal model of the reduct | every theory | `Zetesis.Ferraris.stable_iff_minimal_reduct` | Ferraris (2005) |
| 2 | a minimal set that is closed under the rules of the reduct and satisfies its constraints | programs of rules | `Zetesis.NormalFerraris.answer_set_iff` | Gelfond and Lifschitz, *The Stable Model Semantics for Logic Programming* (1988); with constraints and `not not`, Lifschitz, Tang and Turner, *Nested Expressions in Logic Programs* (1999) |
| 3 | the least set closed under the rules of the reduct, when it satisfies the constraints | programs of rules | `Zetesis.Semantics.stable_iff_gamma`; from the definition for formulas, `Zetesis.NormalFerraris.ferraris_answer_set_iff_closure` | Gelfond and Lifschitz (1988); with constraints and `not not`, Lifschitz, Tang and Turner (1999) |
| 4 | the least set closed under the rules of the reduct relative to a seed, when the seed is the part of that set within the atoms under `not`, or within any larger set of atoms, and the constraints hold | programs of rules | `Zetesis.Semantics.stable_iff_exists_seed`; as a finite test, `Zetesis.FiniteClosure.stable_iff_accepted_seed` | |
| 5 | the least set closed under the facts and rules, when it satisfies the constraints | theories whose every formula is a fact `a`, a rule `B → a`, a constraint `B → ⊥` or `⊥`, where a body `B` is built from atoms, `⊥`, `⊤`, `∧` and `∨`; also with constraints `¬F` | `Zetesis.PositiveTheory.stable_iff_least_constraints`; with the constraints `¬F`, `Zetesis.ConstrainedPositive.positive_stable_iff` | van Emden and Kowalski, *The Semantics of Predicate Logic as a Programming Language* (1976), for bodies that are conjunctions of atoms; as an answer set, Gelfond and Lifschitz (1988); bodies with "or" and constraints, Lifschitz, Tang and Turner (1999) |
| 6 | a model in which every atom is the head of a fact, rule or choice whose body is true | theories whose every formula is a fact `a`, a rule `B → a`, a choice `a ∨ ¬a`, `¬a ∨ a`, `B → a ∨ ¬a` or `B → ¬a ∨ a`, a negated formula `¬F` or `⊥`, where a body `B` is built from atoms, `⊥`, `∧`, `∨` and negated formulas, with a rank on atoms that is lower for each atom of a body outside negation than for the head. No head is a disjunction of atoms | `Zetesis.TightPlans.stable_iff_ranked_support` | Fages, *Consistency of Clark's Completion and Existence of Stable Models* (1994), for rules with `not`; in this form, Erdem and Lifschitz, *Tight Logic Programs* (2003); for formulas, Ferraris, Lee and Lifschitz, *Stable Models and Circumscription* (2011) |
| 7 | stage `n` of a sequence of stages, for an `n` above every rank, when it satisfies the constraints: stage 0 is empty, and each next stage is the least set closed under the rules of the reduct relative to the stage before | programs of rules with a rank on atoms, below a finite bound, in which no atom of a positive body is above the head and every atom under `not` is below it; with one pass over the rules for each rank in place of each stage, programs whose every dependency lowers the rank; both also with constraints `¬F` | `Zetesis.StratifiedEvaluation.answer_set_iff`; `Zetesis.AcyclicEvaluation.answer_set_iff` | Apt, Blair and Walker, *Towards a Theory of Declarative Knowledge* (1988), for stratified programs and their model; as an answer set, Gelfond and Lifschitz (1988) |
| 8 | a model for which a complete search of its proper subsets finds no model of the reduct | every theory | `Zetesis.ReductRegions.stable_iff_no_countermodel` | |
| 9 | an answer set of the base theory, extended by the heads of the definitions whose bodies hold in it | a theory extended by one layer of definitions of new atoms: the body of a definition is a conjunction of atoms of the base theory, so no definition reads a defined atom | `Zetesis.TerminalDefinitions.stable_iff` | |
| 10 | a finite list of atoms that a finite check accepts | a theory given as a table of formula nodes and a list of the nodes it asserts | `Zetesis.FiniteMembership.check_iff_answer_set` | |
| 11 | a total fixed point of the well-founded operator, when it satisfies the constraints | programs of rules | `Zetesis.WellFounded.stable_iff_w_fixed`; for the narrowing that a search applies, `Zetesis.WellFounded.stable_iff_narrow_fixed` | Van Gelder, Ross and Schlipf, *The Well-Founded Semantics for General Logic Programs* (1991), for rules with `not` and no constraint |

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

Classes of programs for which a cheaper test decides membership. Form 6 has
the theories with a rank that is lower for each atom of a body outside negation
than for the head; these modules add the recognizer of such bodies and the test
of support as a computation over a table of formulas. Form 7 has the stratified
programs, and form 9 the theories extended by one layer of definitions. For
heads that are disjunctions of atoms, a model of the theory is an answer set
when the rank holds and each of its atoms has a rule or a choice whose body is
true and in whose head it is the only true atom; chapter 6 has the converse.
Where the test of support does not establish membership, an exact check
completes the verdict, and an interrupted check gives none.

[TightPlans](../Zetesis/TightPlans.lean),
[TightBodyRecognition](../Zetesis/TightBodyRecognition.lean),
[TightEvaluation](../Zetesis/TightEvaluation.lean),
[ShiftedSupport](../Zetesis/ShiftedSupport.lean),
[CertifiedExecution](../Zetesis/CertifiedExecution.lean),
[StratifiedEvaluation](../Zetesis/StratifiedEvaluation.lean),
[AcyclicEvaluation](../Zetesis/AcyclicEvaluation.lean),
[TerminalDefinitions](../Zetesis/TerminalDefinitions.lean).

### 5. The search

A region is the set of interpretations between a lower and an upper bound. A
consistent region, whose lower bound lies within its upper bound, is a partial
interpretation, each atom true, false or undefined; a region that is not
consistent holds no interpretation. A search enumerates the members of a
family: the answer sets, which are those of the theory that satisfy the
search's restrictions, or the counterexamples of a candidate, which are its
proper subsets that satisfy the reduct. A coverage tree records a finished
search. Each node chooses an atom of its region or narrows it, and each leaf
is refuted or holds one accepted interpretation, so the accepted leaves are
exactly the members of the family in the root's region. A model of the
theory is an answer set exactly when a tree for its counterexamples accepts
no leaf (form 8). Narrowing keeps every member of the search's family, and
the algebra states the joint fixed point of refinement operators as a closure
operator on regions. A complete search establishes the members of its family
in its root's region, and no more. The world view, the family of every answer
set of the theory, is established when the candidates hold every answer set
of the theory, each candidate is classified exactly and each accepted
candidate is kept.

[Search](../Zetesis/Search.lean),
[PartialInterpretation](../Zetesis/PartialInterpretation.lean),
[Frontier](../Zetesis/Frontier.lean),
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

Necessary conditions on the members of a class. Candidate generation may use
them in any region, and they establish no membership. Each atom of an answer
set is the only true atom in the head of a rule whose body is true, or the atom
of a choice whose body is true, when every formula of the theory is a rule with
a disjunction of atoms for its head, a choice of one atom, a negated formula or
falsum. A set closed under every producer whose body may be true contains every
answer set that lies within its permitted atoms. The least such set in a
region becomes smaller as the region becomes more precise, so the operator
that makes every other atom false is a refinement operator of the algebra of
chapter 5. For a program of rules, the well-founded operator is the
specification of the solver's negative propagation. From a partial
interpretation it makes true the head of each rule whose body is true, and
false each atom of the greatest unfounded set, the complement of the least set
closed under the rules whose bodies are not false. It keeps every answer set,
from every region. Joined to the region, it keeps every decision as well, so
that narrowing is a refinement operator too. The least fixed point of the
operator is the well-founded model, which every answer set extends, and a
total interpretation is one of its fixed points exactly when it is the least
set closed under the rules of its own reduct that have a head (form 11). That
every region closed under the solver's propagation steps, consistent or not,
is a fixed point of that narrowing is not proved: a reference implementation
for tests and that lemma are owed. A row states that every member
of its class that satisfies the row's conditions satisfies its outputs, in
whatever region the row was found. The decisions that a derived contradiction
used refute every region that makes all of them. A proper subset that models
the reduct relative to a candidate gives a restriction that excludes exactly
the candidates it refutes, and so no answer set. Where the theory keeps such a
subset as a countermodel when the candidate grows, as rules with positive heads
and bodies of positive formulas and negated atoms do, a subset found at a model
of the theory refutes every superset of that model.

[DisjunctiveSupport](../Zetesis/DisjunctiveSupport.lean),
[ExternalSupport](../Zetesis/ExternalSupport.lean),
[SupportTransposition](../Zetesis/SupportTransposition.lean),
[PossibleFoundedness](../Zetesis/PossibleFoundedness.lean),
[PossibleFoundednessPublication](../Zetesis/PossibleFoundednessPublication.lean),
[PossibleFoundednessOperator](../Zetesis/PossibleFoundednessOperator.lean),
[WellFounded](../Zetesis/WellFounded.lean),
[WellFoundedModel](../Zetesis/WellFoundedModel.lean),
[AlternatingFixpoint](../Zetesis/AlternatingFixpoint.lean),
[Examples/WellFounded](../Zetesis/Examples/WellFounded.lean),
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

The constructs beyond the rule of chapter 3. Each is given as a formula, with
laws for its truth in an interpretation and under the reduct: heads with
negation, conditions and disjunction; conditional literals in bodies; choices
and their bounds; aggregates in bodies and in heads; weighted thresholds;
minima and maxima. An objective is no formula. It is a cost on interpretations,
and an optimal answer set is an answer set whose cost no answer set of the
theory undercuts.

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

A rule with variables stands for its ground instances: the program is exactly
the instances of its rules. A selection of instances may depend on the set of
atoms it is given. It is enough when, for every set of atoms, it holds each
instance whose positive body is in that set, whose filter holds and which the
candidate enables: the least set closed under the heads it yields is then
`Gamma`. These modules state how such a selection is found: rounds that use
only new atoms, work divided among workers, bindings and the domains of
variables, the values of terms and arithmetic. They also state two
simplifications that change no answer set. An atom derived from facts by rules
with one atom for a head and a body of such atoms may be read as true, when the
emitted theory keeps those derivations. An atom that the theory mentions only
inside antecedents of implications, where a rule has its body, may be read as
false.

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

### 10. Stored data

Finite representations of what the earlier chapters define, as models in Lean,
each with the law that joins it to its meaning: formulas as a table of nodes,
the finite membership check over that table, interpretations as machine words,
and atoms and relations as catalogs and columns; and the accounts of work and
storage, with the laws of their sums and bounds. That the solver's code agrees
with a model is a separate obligation. The manual records it under
[Connecting proofs to implementations](../../docs/book/lean/correspondence.md),
and some of these models have no counterpart in the present solver.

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
