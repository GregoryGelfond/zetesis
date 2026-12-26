# A map of the central theorems

Follow the logical question to its definitions and hypotheses. The table is a
reading path, not a theorem-count claim or a substitute for the declarations.
The maintained full index is
[`proofs/theorems.json`](https://github.com/GregoryGelfond/zetesis/blob/main/proofs/theorems.json).

| Question | Module and central law | Required boundary |
| --- | --- | --- |
| What makes an interpretation an answer set? | `Ferraris.stable_iff_minimal_reduct` | Fixed original theory and candidate |
| What algebra do candidate generation and the membership check share, and why does the order of narrowing not matter? | [`Algebra`](https://github.com/GregoryGelfond/zetesis/blob/main/proofs/Zetesis/Algebra.lean): `joint_closed`, `joint_least`, `joint_extensive`, `joint_monotone`, `joint_idempotent`, `joint_sound`, `terminal_agreement`, `Reaches.eq_joint`, `fair_iteration_reaches_joint`, `refines_wf` | Refinement operators are monotone, only add decisions and are sound for their class, and the family is fixed during the iteration; a fair iteration's termination needs finitely many atoms. That the Rust narrower computes the operators and iterates them to a fixed point is a Rust obligation |
| Why are the answer sets a nested walk, and why can the search not decide membership? | [`Algebra`](https://github.com/GregoryGelfond/zetesis/blob/main/proofs/Zetesis/Algebra.lean): `answer_sets_nested`, `answerSetVerdict_accepts`, `countermodelVerdict_accepts`, `inner_verdict`, `countermodel_verdict_independent`, `RefinementOperator.sound_of_narrower` | A walk's leaf decision accepts, refutes or leaves undecided each candidate; an undecided candidate certifies nothing. The membership check is built from the theory and the candidate alone (`countermodelSubjects`) |
| When does a fold over a walk that may stop decide its value? | [`Algebra`](https://github.com/GregoryGelfond/zetesis/blob/main/proofs/Zetesis/Algebra.lean): `foldVerdict_absorbed`, `foldVerdict_complete`, `foldVerdict_empty`, `foldVerdict_undecided`, `foldVerdict_without_absorber` | Early decision only at an absorbing element, final for one walk's members; otherwise only on completion, with an empty family never the unit. A reduction without an absorbing element, such as `min`, decides only on completion |
| Can support guards be grouped by shared condition? | [`SupportTransposition`](https://github.com/GregoryGelfond/zetesis/blob/main/proofs/Zetesis/SupportTransposition.lean): `original_exact`, `frozen_exact`, `answer_sets_in_context`, `unconditional_guards_omitted` | Exact head-condition incidences; double-negated guard families and unchanged context. Frozen truth agrees for arbitrary outer and tested interpretations; a guard whose requirement is the true formula may be left out. Concrete grouping, and finding the heads with an unconditional producer, remain Rust obligations |
| When may complete pair exclusions become one at-most-one constraint? | [`PairwiseExclusions`](https://github.com/GregoryGelfond/zetesis/blob/main/proofs/Zetesis/PairwiseExclusions.lean): `original`, `frozen`, `stable_in_context` | Distinct carrier indices and exact coverage of every unordered pair, with no outside or self edges. Repetition and orientation are unrestricted; Rust coverage certification, source validation and native threshold execution remain separate |
| Does the computed frozen DAG evaluate that reduct? | `ReductEvaluation.values_correspond`, `roots_true_iff` | Finite indexed formula semantics; mask correctness is derived, not assumed |
| Does finite subset search decide membership? | `FiniteMembership.check_iff_answer_set` | Supplied finite candidate, decidable atom equality; subset coverage is constructed |
| Are the evaluator's child, mask and root reads present? | `Refinement.IndexedEvaluation.satisfies_reduct_exact`, `satisfies_reduct_iff` | Admitted DAG and root positions; the computed mask supplies its own coverage |
| Do checked operand spans preserve finite connective truth? | `Refinement.OperandArena.validate_exact`, `original_exact`, `reduct_exact`, `frozen_exact` | Complete spans and backward references; an explicit mask bit must equal original truth. Ordered duplicates and empty identities are preserved |
| Does a finite operand table compute its own correct mask? | `Refinement.OperandTable.original_exact`, `reduct_exact` | Admitted tables; the paired pass derives both original and reduct truth. Runtime scheduling, inline storage and Rust arena correspondence remain unproved |
| Does low-bit-first counting cover all proper subsets? | `SubsetCounter.proper_iff_visited`, `countermodel_search_iff` | Distinct supplied atoms; tracked count and finite counter coverage are proved |
| When does least closure suffice? | `Semantics.stable_iff_gamma` | Normalized single-head rules and constraints |
| Does the sequential rule scan compute that closure? | `FiniteClosure.closure_exact`, `accepts_exact`, `empty_completes` | Finite normalized rules with true filters retained and false filters omitted; explicit head-list scan bound |
| Do packed scans preserve the computed least closure? | `Refinement.PackedClosure.close_completes`, `close_exact` | Bounded atom coordinates, direct 32-bit construction and proved scan/flag correspondence |
| Do final packed checks establish seed acceptance? | `Refinement.PackedAcceptance.check_exact`, `check_sound` | Seed belongs to the supplied carrier; a carrier that holds every atom under negation separately establishes answer-set soundness |
| Does packed construction preserve atom membership? | `Refinement.PackedInterpretations.pack_exact`, `export32_exact` | In-range inserted coordinates; mathematical word operations, with Rust effects and extraction separate |
| Does each word-iterator step preserve the export? | `Refinement.PackedWordIterator.step_refines`, `packed_exact` | Checked numeric halves and derived cursor/storage invariants; actual Rust byte conversions remain separate |
| Do packed set/clear operations give complete subset coverage? | `Refinement.PackedSubsets.proper_iff_visited`, `check_packed_iff_answer_set` | Constructed finite selected-coordinate scan and proved word updates; total mathematical denotation is not malformed-input admission |
| Are completed streaming membership verdicts exact? | `Refinement.CounterSearch.completed_check_exact`, `accepted_is_answer_set` | Distinct finite candidate, admitted DAG and roots; one computed mask and explicit query fuel, not a machine-work budget |
| Does the packed stream decide the same membership? | `Refinement.PackedCounterSearch.check_refines`, `completed_check_iff_answer_set` | Candidate shape and padding; admitted DAG and roots; selected coordinates and query agreement are derived |
| Do structural checks justify indexed evaluation? | `Refinement.TheoryAdmission.validate_exact`, `validate_phases`, `scan_refusal_exact`, `rootScan_exact`, `validated_reduct_exact` | Ordered finite validator, supplied dimension and host bounds. The refinement package proves the generated admission step and its validators against it; the constructor's wrapper, allocation and owner remain separate |
| Why do normal and formula checking agree on this fragment? | `NormalFerraris.answer_set_iff`, `ferraris_answer_set_iff_closure` | The specified filter-aware translation and one shared atom universe |
| Why may only the atoms under negation be guessed? | `Semantics.accept_sound`, `stable_complete`, `stable_iff_exists_seed` | The supplied carrier holds every atom under negation |
| Why may the closure route narrow the seeds' region by its two closures, and refute it by a constraint? | `Bounds.narrowed_contains_accepted`, `lower_constraint_refutes` | The two closures are the least fixed points of the must and may readings over the admitted program; each offered seed is still checked in full |
| When may a constraint over a keyed value ask for the one atom the key admits? | `KeyedConstraints.one_value`, `digit_carry_asked`, `asked_constraints_preserve` | The relation is keyed in every answer set of the rest of the program; truncating division; the digit's and the carry's ranges |
| When may a fixed constraint block lose repeated witnesses? | [`FixedWitnessConstraints.bodies_fire_together`](https://github.com/GregoryGelfond/zetesis/blob/main/proofs/Zetesis/FixedWitnessConstraints.lean), `KeyedConstraints.asked_constraints_preserve` | Complete correlated projection, true fixed conditions on answer sets of the unchanged rest, and residual bodies depending only on retained keys; producer coverage, typed substitution and diagnostics remain Rust obligations |
| Why may a region of formula candidates be narrowed by the readings, and why is a leaf a classical model? | `FormulaBounds.read_sound`, `never_root_refutes`, `known_sound`, `unsupported_cut`, `decided_leaf_models` | The Rust readings agree with `read`; the support cut needs the covered producer fragment |
| When may a bounded leaf specialization refute a region? | `LeafRefinement.necessary_refutes`, `enumeration_refutes`, `lanes_refute`, `learned_refutes` | A necessary predicate; complete covering enumeration, or an entailed core decided by the region. Rust encoding, work admission and interrupted-state handling remain obligations |
| Why may a clause or a body be narrowed as one node over its operands, by counters? | `FormulaBounds.disj_chain_unit`, `conj_chain_unit` and the sure and never chain laws, in `FormulaChains.lean` | Each chain rule is a sequence of the binary `Known` rules; the Rust chains are trees of one connective |
| Why may an atomic choice be read as a producer, and a producer be blocked by what propagation knows? | `FormulaBounds.unsupported_cut_with_choices`, `sole_rule_forces_with_choices`, `sole_choice_forces`, `known_blocked_no_support` | The covered fragment with its choices; a stable model is a classical model, where the knowledge is sound |
| Why may a restriction, an objective bound or the support restriction, narrow a region without producers? | `FormulaBounds.restriction_forces`, `restriction_cuts`, `restricted_stable_narrowing` | Every model still sought satisfies the restriction; the theory's and the restriction's knowledge are each carried on their own |
| When may a stronger bound replace an earlier one? | `ObjectiveBounds.replacement_preserves_candidates_relative`, `consequence_survives_tightening_relative` | The new bound implies the old bound under the unchanged permanent predicate, which includes the original theory. The standalone-implication laws remain available. Mutable knowledge and active worker generations are separate implementation obligations |
| Can mandatory choices supply an objective lower bound? | `RequiredChoiceCosts.partition_residual_bound`, `lexicographic_lower_bound`, `lower_bound_preserves_answer_sets`, `lexicographic_lower_bound_strict`, `lower_bound_preserves_answer_sets_strict` | Disjoint coalesced keys, nonnegative minima and an eligible member in each active group; selected residual costs are retained. The original reduct is unchanged; source capture, implication checks and bound compilation remain unproved. The laws cover both the inclusive comparison of `ObjectivePlan::bound` and the strict one of `ObjectivePlan::strict_bound` |
| How can exclusions raise a mandatory group's objective lower cost? | [`ChoiceMinimumLayers.increments_le`, `group_lower_le`, `conjoin_necessary`](https://github.com/GregoryGelfond/zetesis/blob/main/proofs/Zetesis/ChoiceMinimumLayers.lean) | Ordered nonnegative weight increments, an eligible witness for every active group, and sound exclusion of cheaper keys. Independent necessary comparisons are conjoined, not added. The group-to-priority partition, concrete compiler, resource behavior and useful partial propagation remain separate obligations |
| May propagation read ordered rows from contiguous storage? | `AdjacencyRows.slice_exact`, `fold_exact` | Row boundaries equal the lengths of preceding rows; order, duplicates and empty rows are preserved. Rust construction and resource accounting remain unproved |
| Why does a walk by several workers emit every accepted leaf once, whatever the interleaving? | `Pending.Step.perm`, `Pending.Search.exhausted` | The workers' deques and the regions they hold are one frontier of the coverage tree; the order is the walk's |
| Is a region of the search a partial interpretation? | [`PartialInterpretation`](https://github.com/GregoryGelfond/zetesis/blob/main/proofs/Zetesis/PartialInterpretation.lean): `toRegion_contains_iff`, `ofRegion_toRegion`, `toRegion_ofRegion`, `extends_iff_inside`, `Region.contains_none_of_not_consistent` | A consistent region is the region of exactly one partial interpretation, whose total extensions are its interpretations, and extension is the precision order; a region that is not consistent contains no interpretation. That the Rust `PartialInterpretation` denotes one is a Rust obligation |
| What may propagation conclude from a partial interpretation of a program of rules? | [`WellFounded`](https://github.com/GregoryGelfond/zetesis/blob/main/proofs/Zetesis/WellFounded.lean): `unfounded_iff_complement_closed`, `greatest_unfounded_iff_not_possible`, `narrow_extensive`, `narrow_monotone`, `narrow_sound`, `containment` | The rules of `Semantics`; constraints are not read. The well-founded operator of Van Gelder, Ross and Schlipf is monotone from every region and keeps every answer set. Joined to the region it keeps every decision as well, so that narrowing, `WellFounded.operator`, is a refinement operator; a family concludes at least as much when the narrowing leaves unchanged every region that the family leaves unchanged, consistent or not. It is the specification of the solver's negative propagation: that premise is not proved of the Rust steps, and a reference implementation for tests and that lemma are owed |
| Where does the well-founded operator meet the membership check? | [`WellFoundedModel`](https://github.com/GregoryGelfond/zetesis/blob/main/proofs/Zetesis/WellFoundedModel.lean): `stable_iff_w_fixed`, `stable_iff_narrow_fixed`, `model_consistent`, `model_contains`, `model_partial_model`; [`AlternatingFixpoint`](https://github.com/GregoryGelfond/zetesis/blob/main/proofs/Zetesis/AlternatingFixpoint.lean): `model_eq_alternating` | A total interpretation is an answer set exactly when it is a fixed point of the operator that satisfies the constraints. The least fixed point, the well-founded model, is consistent for every program, and every answer set extends it. For a program with no atom under `not not` it is the alternating fixpoint, the least fixed point of the narrowing by the reduct bounds. The solver keeps its reduct check; no Rust correspondence is proved |
| Which atoms can a region still found when bodies are formulas? | [`PossibleFoundednessOperator`](https://github.com/GregoryGelfond/zetesis/blob/main/proofs/Zetesis/PossibleFoundednessOperator.lean): `possibly_founded_closed`, `possibly_founded_least`, `possibly_founded_antitone`, `stable_sub_possibly_founded`, `containment` | A theory whose roots the given producers and atomic choices cover. The least set closed in a region under the producers whose relaxed bodies may be true holds every answer set in the region, and a more precise region has a smaller one, so `PossibleFoundedness.operator`, which makes every other atom false, is a refinement operator; a family makes at least the same atoms false when the operator leaves unchanged every region that the family leaves unchanged, consistent or not. How it compares with `WellFounded.operator` on a program's translation is not proved, and no Rust correspondence is proved |
| Why could the removed clause search narrow by classical consequence? | `FormulaRegions.classical_consequence_forces`, `no_model_refutes` | Every stable model is a classical model; the reduct still decides each leaf |
| When may a streamed constraint force an open atom? | `StreamedConsequences.unit_preserves_models`, `unit_preserves_answers`, `steps_preserve`, `steps_bounded` | Authenticated scalar-passing original constraint, one open occurrence and all others sure; monotone preserving closures and fresh carrier pivots. Query coverage, shared allowance accounting and Rust execution remain separate obligations |
| When is a streamed constraint family closed? | `StreamedSubjects.occurrence_row`, `fresh_step_reaches`, `complete_no_consequence_closed`, `grouped_joint_eq` | Authenticated original instances, successful scalar evaluation, complete scan coverage and no consequence over the fixed family. A first consequence is only a step; cursor completion and Rust failure/receipt behavior remain separate obligations |
| Why does a covered query tree over a candidate's subsets prove stability, and a leaf refute it? | `ReductRegions.stable_iff_no_countermodel` | The tree's validity is proper-subset modelling of the frozen reduct |
| Why may the query narrow over the original formulas under the candidate's mask? | `ReductRegions.masked_read_eq_reduct`, `masked_known_sound` | The mask is each formula's truth in the candidate; a masked formula has no rules of its own |
| May several workers divide one candidate's subset query? | `InnerQuery.exhausted_walk_stable`, `emitted_refutes`, `exhausted_walk_decides` | The published regions and the regions the query visited are one frontier of its tree; its count reaches zero only when that frontier is empty, and a stop or an undecided leaf prevents the stable verdict |
| Does canonicalizing shared seed handles preserve truth? | `SeedSelections.materialization_exact` | Sorting is a permutation and deduplication preserves denoted atom membership |
| Does a retained position resolve to the same atom in the full carrier? | `GatePositions.retained_position_exact` | Filtering indexed atoms preserves their original dense positions and their ranks among the retained atoms |
| Can interpretations share a catalog without sharing truth? | `ModelSelections.unselected_entries_irrelevant` | Selected positions decode to the same atoms; storage outside the selection adds no true atom |
| Can grounding discover identities without changing an old interpretation? | `AtomCatalogs.discovery_preserves_interpretation` | Selected positions lie in the committed prefix; appending a pending suffix preserves their atoms |
| Can lookup combine a shared base and a local suffix? | `ClosedCatalog.find_sound`, `find_none_iff`, `find_exact` | Component soundness and coverage justify lookup and absence; global uniqueness is needed only for exact position equality |
| Can occurrences share identities while retaining their selected interpretation? | `CanonicalCatalog.selection_exact`, `normalized_selection_exact` | Occurrences decode through canonical IDs; normalization is a permutation followed by duplicate removal, with no numeric ID-order premise |
| Can selected canonical identities survive extension or transfer? | `CanonicalCatalog.append_preserves_interpretation`, `owner_transfer_preserves_interpretation` | Selected mapped IDs lie in the old prefix for append; transfer preserves each selected decoded atom |
| Does canonical substitution preserve ordered argument values? | `CanonicalTemplates.substitute_decodes`, `variables_are_scope_reads` | The decoder is total on the available identity type; repeated occurrences and missing variables are retained; Rust establishes scope and readable-prefix validity |
| When do carrier coordinates preserve atom identity and order? | `CarrierCoordinates.decode_injective`, `decode_before_iff` | Signature and domain decoders are injective; order additionally requires each decoder to preserve and reflect the supplied relation, not merely increasing IDs |
| Must sparse selection enumerate or rank the whole carrier? | `CarrierCoordinates.sparse_membership_iff` | Injective signature and domain decoders; only the selected coordinate list must be finite, with no whole-carrier cardinality or ordinal premise |
| Do equal raw positions or shared vocabularies identify atom rows? | `CanonicalCatalog.raw_ids_do_not_determine_interpretation`, `CarrierCoordinates.shared_vocabulary_does_not_identify_atoms` | Counterexamples distinguish decoded meaning from raw equality and shared vocabulary from atom-row scope |
| Can lanes combine a strict-subset availability scan? | `PartitionedScan.partition_count_exact`, `one_forces_strict_drop` | Exact occurrence coverage, frozen candidate and fitting domains; machine arithmetic and synchronization remain separate |
| Can dependency order change original formula evaluation? | `DependencySchedule.observed_roots_equal` | Initial agreement, ready dependency reads, reference equations and covered roots; packed levels and concurrent execution remain separate |
| Can a stored mask evaluate a reduct? | `Ferraris.masked_eval_iff_reduct` in `FerrarisMask` | Mask agrees with original truth at every formula; arbitrary tested interpretation |
| Can joins be decomposed? | `Lifted.composition_exact` | Binding, filtering, gates and projection denote the supplied template |
| Can ordered rows be normalized in one pass? | `OrderedNormalization.ordered_normalization_exact` | Adjacent order, transitivity and antisymmetry preserve the row set in strict unique order |
| When may equality columns prefilter full matches? | `ColumnRelations.full_matches_preserved` | Exact dictionary/columns, supplied rows and a total matcher entailing the equalities |
| When does table projection preserve complete rows? | `FiniteTables.narrowing_preserves_rows` | Original coherent row occurrences and complete domains; no ASP source-completeness claim |
| Can table preselection preserve positive binding families? | `TableBindings.indexed_matches_preserved`, `join_family_preserved` | Exact row bits, successful flat-match domain necessity and the same finite join schedule; ordered source/row witnesses and bindings are retained |
| Can a completed row selection be reused? | `TableBindings.completed_selection_reused`, `selection_consumer_preserved` | The exact ordered posting and its necessary filter are unchanged. Rechecking selected rows preserves the ordered input to later matching and scalar evaluation; concrete owner and packed-bit correspondence remain unproved |
| Can necessary domains remove impossible join prefixes? | `DomainBindings.complete_binding_survives`, `kept_binding_survives`, `guarded_continuations_exact` | Domains cover complete argument values; a binding no comparison excludes belongs to the narrowed candidates; every row with a complete continuation survives; order and multiplicity are preserved |
| How do alternative producers propagate argument bounds? | `DomainProducers.transfer_monotone`, `derivation_covered` | Mandatory inputs intersect, alternatives union, Unknown is unrestricted; finite recursive derivations belong to any closed upper-bound assignment |
| Can relation storage grow without changing old queries? | `RelationExtension.acceptance_preserved` | Existing rows and dictionary meanings survive extension |
| When does a worker reservation bound active owner storage? | `StorageOwners.active_storage_within_limit` | Each owner's capacity and the active-owner count respect their declared bounds; concrete allocation and scheduling remain separate premises |
| How does retained cache storage compose with active allowances? | `StorageOwners.sum_within_component_bounds`, `shared_idle_active_within_limit` | Pointwise shared/idle bounds and active maxima fit the admitted sum; complete disjoint owner accounting and concrete capacity bounds remain consumer obligations |
| Do incremental positive joins cover every new combination once? | `DeltaJoins.partition_complete`, `partition_disjoint` | Source occurrence identities and old prefixes of the current row domains |
| When can a scalar round omit old positive bindings? | `DeltaRounds.coverage_of_first_delta`, `delta_step_exact` | Current/old row correspondence, complete first-new selections and old enabled consequences already in current truth; bootstrap is separate |
| May a round record heads as positions, and take a block of rows whole? | `RowSteps.marks_are_new_atoms`, `marks_distinct`, `block_heads`, `block_places` | A position injective on a carrier of every derived head; no filter or gate reads the stepped value; both relations rank it alike |
| Can an old constraint latch replace rescanning its old bindings? | `DeltaRounds.latched_constraints_exact` | Exact whole-family old-trigger history, growing positive truth, fixed gates and new-binding coverage |
| May a scope omit unrelated binding slots? | `BindingScopes.readAll_restrict` | Every requested slot belongs to the retained scope; absence is explicit |
| Does borrowed atom lookup denote the materialized tuple? | `AtomKeys.membership_identity` | Successful substitution preserves the predicate and argument order |
| Can atoms share contribution storage without changing their observations? | `SourceContributions.chain_preserved`, `record_other` | Unchanged entries along a finite chain; distinct atom identities in the append log |
| Can impossible seed regions be skipped? | `GateRestrictions.answer_set_avoids`, `suffix_region_rejected` | Constraint premises witnessed by unconditional facts and the supplied carrier |
| Must an answer-set atom have an applicable producer? | `DisjunctiveSupport.answer_set_supported`, `answer_set_supported_with_choices` | Complete ordinary/atomic-choice producer coverage; ordinary sole-head or enabled choice support; unchanged original theory |
| When may an atom be read as true while grounding? | `CertainAtoms.fixed_satisfies`, `fixed_reduct`, `fixed_stable`, `top_conj`, `top_disj`, `derived_forced`, `derived_kept`, `derived_stable` | The theory and its emitted form both force the atom in every model and every reduct model; an atom derived from atom formulas through implications with a conjunction of derived atoms as antecedent is forced; an emitted theory that keeps each such implication's consequent over some of its atoms keeps the derivations, so the two theories have the same answer sets |
| When may an atom be read as false while grounding? | `DecidedNegation.headless_reduct`, `absent_false`, `emptied_satisfies`, `emptied_reduct`, `emptied_headless`, `absent_stable` | No formula of the theory has an occurrence of the atom outside every antecedent; then no answer set holds it, and replacing its occurrences by falsum keeps the answer sets |
| Can a producer whose body depends on its own head support it? | `ExternalSupport.answer_set_externally_supported`, `answer_set_noncircular_support`, `noncircular_unsupported_cut`, `noncircular_sole_rule_forces`, `noncircular_sole_choice_forces` | Complete ordinary/atomic-choice producer coverage; a body requires the atoms that are its conjuncts; the supporting producer requires neither the atom nor any atom all of whose producers require it; in a region, every other producer is circular or supports the atom nowhere |
| When may candidate domains be narrowed? | `DomainContraction.compatible_contraction` | Unchanged theory, fixed assignment interpretation and activation, recognized constraints and a sound filter |
| Does a formula's truth depend only on its atoms? | `Ferraris.satisfies_congr`, `models_congr` | Interpretations agree on a set containing every mentioned atom |
| When does an atom's completion hold in an answer set? | `DisjunctiveSupport.answer_set_completion` | Complete inventory; every producer of the atom a normal rule with it as sole head; no choice of it |
| When do algebraic consequences force an atom or exclude a region? | `AlgebraicRows.equation_sum`, `equation_isolates`, `equation_forces_true`, `equation_forces_false`, `equation_excludes`, `excludes_region` | Equations of a consequence class in an abelian group; literals giving every other atom its value; `LearnedRegions` carries the forced row into a region |
| Which input decisions justify a classical conflict row? | `RefuterReasons.used_refutes`, `used_row`; `UsedBooleanReasons`, `UsedIntervalReasons`, `UsedThresholdReasons`, `UsedPossibleSums` | Complete cones for every antecedent; original-theory entailment and coverage premises per deduction kind; a missing reason is never an empty cone |
| May a Used replay leave abandoned state untouched? | `UsedClassicalProjection.run_same_classical`, `UsedRankingProjection.completed_replay_preserves_result`, `UsedNeutralInitialization.first_touch_replay_agrees`, `GenerationMarks.next_generation_is_fresh` | The next operation reads only the classical projection; counters are read only through the first-touch adapter |
| Does a paged reason log represent the dense reasons? | `UsedSpanPages.publish_represents`, `interrupted_preserves`, `forget_represents` | The page layout: named pages inside the arena and disjoint, cones clear of every page |
| When is a Used replay unnecessary? | `UsedReplayEligibility.replay_consistent` | A consistent region inside the start that every subject of the family leaves unchanged |
| When do bounds exclude a class or a region? | `AlgebraicRows.double_count_excludes`, `double_count_excludes_region`, `cut_excludes_region`, `double_count_groups` | Families covering the same terms in an ordered commutative monoid, with positive weights for the region forms; for a cut, the shared, missed and remaining terms |
| When may a decided guard strengthen regional count bounds? | `Algebra.guardedLower_sound`, `guardedUpper_sound`, `guardedLower_mono`, `guardedUpper_antitone` | The guarded bound holds for the class; held and possible natural measures bound each contained interpretation. Region refinement preserves guard decisions and tightens these bounds |
| Can one cached count contribution be replaced exactly? | `AlgebraicRows.counting_replace_occurrence` | The old value is a summand of the complete natural fold. Subtracting that occurrence does not truncate; finite-width representability remains separate |
| Can a partially refreshed double count already refute a region? | `AlgebraicRows.partial_double_count_excludes_region` | Both complete families cover the same terms; old bounds hold in an enclosing region and new bounds in the current region. Any contradictory mixture excludes the current region |
| How does a recognized row enter its class? | `AlgebraicRows.entailed_by_patterns`, `entailed_by_part`, `entailed_by_completion`, `lower_of_threshold`, `upper_of_negated_threshold` | A property local to the checked atoms; every violating pattern refuted by the group, every completion pattern checked, or a threshold over atom conditions |
| When does completed source support cover an answer set? | `SourceSupport.stable_inside_closed`, `completed_activity_covers` | Completed producer closure and an explicit original-model/reduct projection premise; no termination or realizability conclusion |
| Which possible-head producer establishes the projection premise? | `NormalSupport.projection_compatible`, `projection_compatible_of_coverage` | Mathematical normalized rules, or a producer covering their proposals; concrete source instantiation remains unproved |
| When is a lazy closure complete? | `LiftedBridge.completed_lazy_stage_exact` | Sound stages, conceptual grounding, final enabled-instance coverage and closure |
| Can a union scan serve independent worlds? | `LazyRounds.world_consequences_exact`, `world_constraints_exact` | Individual-world gates and positive truth are still checked |
| Can empty world masks prune joins? | `WorldMasks.masked_scan_covers_world` | Membership belongs to the current immutable snapshots; no future-carrier conclusion |
| Is reused join storage semantically harmless? | `JoinFrames.retained_frames_irrelevant` | Root reset and child overwrites follow the defined schedule |
| Can a class certificate replace a subset query? | `TightPlans.ranked_support_stable` | Complete original producers, rank, original-model truth and support |
| Can a tight head disjunction be checked by shifted support? | `ShiftedSupport.ranked_support_stable`; necessity `DisjunctiveSupport.answer_set_supported_with_choices` | Complete original producers including positive head disjunctions, a rank placing every unnegated body atom below every head atom, original-model truth and support by a true body whose head has no other present atom; Rust flattening and the optimized check (`TightProducerKind::Shifted`) are not proved to refine it |
| When does positive recursion need only least consequences? | `PositiveTheory.stable_iff_least_constraints` | Positive atomic-head producers and positive constraints; no acyclicity premise |
| Can arbitrary constraints supply additional support? | `ConstrainedPositive.positive_stable_iff` | Positive producer theory, complete original constraint list and exact satisfaction at least consequences |
| When do positive definitions uniquely extend a base answer set? | `TerminalDefinitions.stable_iff`, `unique_stable_extension` | Disjoint base/derived atoms, arbitrary base theory, all derived producers retained and positive base-only definition bodies; source recognition and runtime reconstruction remain separate |
| Can many candidates reuse one reduct representation? | `ParametricReduct.satisfies_reduct` | Authenticated candidate truth, subset membership and exact parametric formula construction |
| Can certificates and residual checks compose? | `CertifiedExecution.completed_membership_exact` | Sound verdict, exact residual answer and completed result |
| Does packed query storage preserve literal truth? | `PackedQueryLiterals.packed_truth` | Defined encode/decode operations; machine bounds remain separate |
| Can payload work be charged as one amount? | `WorkCharge.repeated_eq_charge` | Unchanged control during the compared bookkeeping operations |
| When is a whole work request admitted without changing a refused receipt? | `AtomicWork.accepts_iff_fits`, `accepted_additive`, `accepted_within_limit`, `refused_preserves_prefix`, `above_new_limit_refused`, `charge_zero`, `accepted_composition` | Natural-number complete-demand admission, including imported receipts above a new limit; composition requires both requests to succeed under the same ceiling, and does not combine control observations |
| Can an optional source restrict one meter without a second charge? | `ScopedWork.demand_fits_iff`, `performed_prefix`, `settlement_exact`, `nested_suffix`, `leave_preserves_current`, `finish_decline_iff`, `overflow_is_global`, `zero_source` | Named whole-demand, actual-work and monotone-prefix bounds; explicit scope transitions and refusal origins. Rust refinement, unwind receipts, byte admission and liveness remain separate |
| Which native operations belong to a stopped receipt? | `NativeWorkControl.typed_prefix_contract`, `reserved_attempt_settles_actual` | Finite occurrence trace; typed admission before execution; conserved reservation and actual work within it; no unwind receipt |
| Can a refused native publication preserve identities and retain work? | `NativePublication.aborted_prefix_restores`, `publication_preserves_old_identity`, `stopped_attempt_preserves_owner_and_receipt` | Preparatory arena/table writes only; logical content rather than capacity; old identities remain in the visible prefix |
| Does the fixed native sort fit its comparison reservation? | `NativeSortSchedule.sortCost_bound`, `sortCost_within_reservation`, `returned_comparisons_fit`; `NativeSortWordSpec.leading_zeros_gives_depth`, `returned_comparisons_fit_word` | Derived binary-search, consuming-merge, chunk and doubling bounds; reported-event schedule equality, leading-zero primitive specification and checked machine receipt room remain explicit correspondences |
| What peak is retained after a byte observation succeeds or fails? | `BytePeak.accepted_iff`, `refused_iff`, `receipt_eq_max`, `receipt_covers_inputs`, `observe_zero`, `acceptance_independent_of_previous`, `successive_receipts` | Natural-number observation: only the supplied total is checked, both outcomes retain its maximum with the historical peak; receipt composition neither combines decisions nor authorizes continuing after refusal |
| Can workers reserve work without counting it as spent? | `WorkPermits.grant_conserves`, `settle_conserves` | Grants are covered, settlement partitions used and unused permits |
| Does batched enumeration cover the requested family? | `BatchAccounting.completed_results_exact` | Candidate coverage, sound committed classification and exhaustion |
| Does no output mean inconsistency? | `Outcomes.empty_delivery_can_hide_a_valid_model` | Counterexample: absence of delivery is insufficient |
| When does a collection represent a world view? | `WorldViews.completed_capture_represents_world_view` | Original answer coverage, exact completed classification and complete capture |
| Does a complete optimal family suffice? | `WorldViews.optimal_family_omits_worse_answer` | A strictly worse original answer witnesses the difference |
| Is a fold's value independent of the order its members arrive in? | `AxisFolds.Reduction.fold_perm`, `fold_same_members` | A commutative monoid; idempotence when members may repeat |
| May a fold over a world view stop before the enumeration ends? | `AxisFolds.world_view_fold_decided`, `world_view_fold_complete` | An idempotent reduction; every folded member an answer set; absorption, or else a capture that represents the world view |
| May support completion extend a numeric certificate instead of rebuilding it? | `KeptCertificates.hull_extend`, `hull_declined_stays`, `defined_extend`, `defined_declined_stays`, `kept_rows_prefix` | Append-only rows with stable positions and values; certificates computed as these folds |
| Can projected enumeration retain full answer-set representatives? | `ProjectedAnswers.retain_covers`, `retain_unique`, `selected_property_survives` | A fixed key domain, exact key comparison and membership/objective selection before projection; storage and completion receipts remain separate |

Each module is available under
[`proofs/Zetesis`](https://github.com/GregoryGelfond/zetesis/tree/main/proofs/Zetesis).
Read `Core` before `Transformers`; read `Ferraris` before `FerrarisMask` and
`TightPlans`; read `Lifted` before `LiftedBridge`, `LazyRounds` and `WorldMasks`.
Read the [delta-round argument](https://github.com/GregoryGelfond/zetesis/blob/main/proofs/guide/delta-rounds.md)
for the distinction between a disjoint join partition and complete closure history.
The [worked proof](reading.md) follows the certificate/completion path.
The [normal-rule bridge](normal-rules.md) follows model preservation into
minimality and least closure.

## Source and aggregate laws

The source library is organized around preservation obligations rather than
surface syntax alone. `StructuralBindings`, `FiniteValues`, `ConstructorPatterns`
and `EvaluatedWitnesses` address finite witnesses and checked construction.
`UniversalConditionals`, `ConsequentAlternatives` and `BooleanHeads` preserve
conditional and signed-head meaning. `CountHeadActivity` distinguishes
head permission coalesced by atom from aggregate activity coalesced by complete
tuple. Those equivalence relations cannot be interchanged.

[`ConditionalHeads`](https://github.com/GregoryGelfond/zetesis/blob/main/proofs/Zetesis/ConditionalHeads.lean)
keeps a conditional disjunct's permission separate from condition truth in the
candidate. Its original and frozen formulas explain why a body conjunction is
not a valid replacement. `ConditionalHeadSupport` relates that head to possible
producers under the stated finite coverage premise. The
[conditional-head guide](https://github.com/GregoryGelfond/zetesis/blob/main/proofs/guide/conditional-heads.md)
follows the argument.

`FinitePools.value_context_complete` and `local_occurrences_complete` place
shared finite value expansion below its consumers. A whole-rule product and an
element-local union have distinct scope meanings; neither may be substituted
for the other. `expanded_occurrence_activity` separately authenticates each
pool-expanded position and its eligible grounding witnesses. Equal alternatives
have different occurrence keys, while witnesses of one position share its key;
the membership-only local law does not establish that counting convention. See the
[finite-occurrence guide](https://github.com/GregoryGelfond/zetesis/blob/main/proofs/guide/finite-occurrences.md)
for the coverage assumptions and concrete cursor obligations.

`ObjectiveEligibility.refinement_covers` preserves covered truth through a
three-valued activity refinement. `changing_round_decreases` provides the finite
unknown-count bound when a round resolves at least one optional entry. These
activity laws serve objective and projection preparation; they do not establish
that every possible atom occurs in an answer set or prove Rust producer coverage.


`ParallelGrounding.row_tasks_reconstruct` and `ordered_task_outputs_exact`
preserve complete ordered row occurrences and their emitted outputs across a
contiguous partition. `completed_task_results_exact` exposes the required
agreement of each successful task with that emitter. The separate producer-delta
laws require complete read/write footprints; queued work does not establish
completed publication or component readiness.
`ParallelGrounding.WitnessReplay.unchanged_prefix_reconstructs` and
`unchanged_projection_exact` require the actual shared-prefix premise and retain
task-boundary reset. `ParallelGrounding.SingletonPrefix.singleton_prefix_outputs`
composes the ordered partition with one fixed binding; its counterexample rules
out commuting multiple prefix bindings with block order. The
[parallel-grounding guide](https://github.com/GregoryGelfond/zetesis/blob/main/proofs/guide/parallel-grounding.md)
separates these conditional equations from source ownership, Rust execution,
resource settlement and unselected experiment policies.

`SelectedProducerComparisons.selected_fold_exact` preserves the complete activity
conjunction when each reused comparison is already required at the selected
binding. `SourceActivity.CyclicRows.selected_occurrences_exact` preserves the
ordered selected stream, including duplicates, from equal source occurrences and
scalar decisions. Its replay, whole-pass and finite-trace laws keep the same
current-state consumer; `rows_do_not_determine_activity` rules out caching truth
merely because rows are equal. The [producer-row reuse guide](https://github.com/GregoryGelfond/zetesis/blob/main/proofs/guide/producer-row-reuse.md)
separates these premises from concrete Rust ownership, coverage and resource
obligations.

`ArithmeticFamilies.absent_nested_outcomes` requires uniform absence under a
sound nested-scope classifier; `absent_nested_preserves_family` preserves
admission and warnings when that empty family is omitted. Neither permits
skipping independent enclosing-row or scalar-field validation.

`WeightedHeadActivity.formula_original` extends that independent tuple activity
to signed sums over a complete, duplicate-free key carrier.
`WeightedHeadActivity.bound_frozen` shows why the activated bound constrains
the candidate without supplying reduct support. The canonical finite mask
formula is the mathematical reference; the optimized Rust lowering remains a
separate correspondence.

`ExtremumHeadActivity.formula_original` and `formula_frozen` connect the same
complete-key activities to numeric minimum and maximum. Empty selections have
explicit infinite extrema; `finite_measure_has_witness` requires a selected,
eligible tuple for a finite result. `bound_frozen` retains candidate-only bound
checking, and `stable_in_context` preserves the complete head group when rows
are duplicated or reordered without changing their keys. These laws assume
finite complete tables and mathematical integers; they do not verify source
enumeration, optimized comparison construction or machine endpoints.

[`HeadContributions`](https://github.com/GregoryGelfond/zetesis/blob/main/proofs/Zetesis/HeadContributions.lean)
keeps neutral contributions separate from head permission. Its declared
missing-extremum extension projects present first values before ordered reduction.
`complete_extremum_conservative` preserves the complete-value domain;
`selected_extremum_values` requires complete tuple-key coverage.
`extremum_head_in_context` preserves stable membership under the supplied
original-measure correspondence and unchanged permission formula. The
[worked head argument](https://github.com/GregoryGelfond/zetesis/blob/main/proofs/guide/head-contributions.md)
explains the extension, original/reduct example and exact clingo differences.

`BooleanHeadElements` represents an atom or a truth constant explicitly.
`activity_original` and `activity_frozen` retain the operand and eligibility
semantics; `remove_boolean_permissions` removes constants from atom permissions.
`boolean_group_in_context` proves that a Boolean-only head group can filter
the context's answer sets by its bound without creating atom support. Ordinary
choice keys distinguish Boolean element occurrences from atom identities;
explicit aggregate keys remain complete tuples. These are distinct source
contracts, not requirements to reproduce another solver's internal lowering.
Assigning those keys from the concrete source remains a refinement obligation.
Boolean choice elements follow an explicitly adopted compatibility extension;
the [ASP-Core-2 choice grammar (§4)](https://arxiv.org/pdf/1911.04326) covers
classical atom heads. Observable clingo comparisons corroborate the extension
contract; they do not make its internal data structures authoritative.

[`SignedHeadElements`](https://github.com/GregoryGelfond/zetesis/blob/main/proofs/Zetesis/SignedHeadElements.lean)
extends this distinction to `not` and `not not`. `operand_frozen` fixes either
default-negated operand's truth in the candidate; `activity_frozen` retains the
eligibility formula's own reduct. `signed_permission_frozen` explains why these
operands supply no positive atom permission. Ordinary atomic keys include their
sign, while Boolean keys distinguish pool-expanded occurrences and coalesce
grounding witnesses of one occurrence. `coalesced_group_in_context`
preserves complete answer sets under its finite family and coalescing hypotheses;
`nonproducing_group_in_context` shows that a group without positive atomic operands
can filter the context's answers without creating new support. The embedding into
the earlier head-element laws is mathematical and does not prescribe a compiler
rewrite or verify its source key assignment.

`AggregateReduct.direct_reduct` relates the failing-subset formula to original
and frozen eligibility under complete masks. `ThresholdReduct.reference_original`
and `reference_frozen` give the corresponding equivalence for a nonnegative
weighted threshold recurrence, including repeated conditions at distinct tuple
positions. They do not yet establish a native runtime replacement.
`ThresholdResidues` separates the known and undecided contributions and proves
that every compatible remainder is divisible by a common divisor of the
undecided weights. An interval missed by that progression has no compatible
reading. The bounded interval law also uses the upper reading; excluding one
condition's hypothetical value forces its opposite in every satisfying reading.
Runtime grouping, complementary reductions and event scheduling remain separate
obligations; these laws do not claim every progression point is possible.
`AggregateRanges` establishes bounds
on mathematical signed partial sums. `AggregateDependencies` composes complete
predecessor-indexed value families. Its `Reuse.restart_exact` proves full reset
or direct rebuilding from complete projected inputs under fixed support;
`reuse_rows_exact` preserves the finite ordered traversal and typed failures.
`clauses_exact` maps successful rows to the same clauses, retaining every prior
activation and aggregate equality. Separately, `SupportReuse.reuse_exact` permits
coalescing consecutive equal projections of completed support continuations when
the projection determines both their head image and diagnostic evidence. It
preserves head union, the defined flag and the first zero; it does not preserve
formula-witness occurrences. These laws do not establish concrete source
dependencies, carrier completeness or Rust cursor/resource correspondence.
`ObjectiveTransport` and `ExtremumPresence` retain the distinction between
possible carriers, realized values and objective presence.

[`OrderedBounds`](https://github.com/GregoryGelfond/zetesis/blob/main/proofs/Zetesis/OrderedBounds.lean)
connects numeric measures to logical bounds. `separated_comparison` requires the
bound to have the same ordering against every integer. `constant_aggregate`
then proves original and frozen equivalence for the complete canonical aggregate;
`replacement_in_context` permits that replacement under arbitrary connectives.
`measured_head_in_context` retains the head's separate positive permissions.
These are all-mask laws, not simplification by a single candidate's truth.

[`ObjectivePriorities`](https://github.com/GregoryGelfond/zetesis/blob/main/proofs/Zetesis/ObjectivePriorities.lean)
retains the correlation between fields of an eligible objective row.
`completed_presence` requires numeric weight and priority at the same completed
binding; `independent_fields_invent_priority` gives a counterexample to separate
field projection. `partition_vector` and `partition_optima` preserve costs and
optimal ties when complete rows are partitioned by their fixed priority. The
priority layout remains shared across candidates, including zero-valued slots.

[`SourceSupport`](https://github.com/GregoryGelfond/zetesis/blob/main/proofs/Zetesis/SourceSupport.lean)
separates producer closure from semantic coverage. `unchanged_round_closed`
establishes closure after a complete round; `stages_inside_closed` additionally
assumes monotone proposals. `stable_inside_closed` uses the explicit
`ProjectionCompatible` premise: intersecting an original model with a closed
carrier still models its frozen reduct. Minimality then gives carrier coverage.
`completed_activity_covers` supplies optional/absent objective activity from
that coverage. The [proof guide](https://github.com/GregoryGelfond/zetesis/blob/main/proofs/guide/source-support.md)
explains why neither an empty delta nor a finite stored prefix proves the source
projection premise or termination.

[`AggregateInvariants`](https://github.com/GregoryGelfond/zetesis/blob/main/proofs/Zetesis/AggregateInvariants.lean)
provides `sum_invariant` for optional zero contributions and `extremum_invariant`
for optional values absorbed by the required extremum. Required keys must survive
and actual keys must lie within the possible carrier; the extremum law states
its order and empty-endpoint assumptions explicitly. Optional keys may be
correlated. `fixed_priority_presence` connects a fixed resolved value with
complete eligible rows and a numeric weight from the same binding.

[`SourceMeasures`](https://github.com/GregoryGelfond/zetesis/blob/main/proofs/Zetesis/SourceMeasures.lean)
defines the finite measures of key selections between required and possible
keys. `carrier_membership` characterizes that enumeration;
`actual_value_covered` includes every actual active selection.
`invariant_carrier` gives the singleton case. `source_priority_presence`
retains complete binding and numeric-field requirements. Required count and
sum laws describe intervals and seeded subset sums. The required-extremum
law describes the required result together with strictly preceding optional
values, under explicit order and empty-endpoint laws.

[`IntegerEnvelopes`](https://github.com/GregoryGelfond/zetesis/blob/main/proofs/Zetesis/IntegerEnvelopes.lean)
proves bounds along directed comparisons and through affine expressions.
Endpoint rounding is mathematical integer division. `filtered_bindings_exact`
states that complete envelope enumeration followed by the original guard gives
exact bindings. Source recognition and machine arithmetic remain separate.

[`RemainderIntervals`](https://github.com/GregoryGelfond/zetesis/blob/main/proofs/Zetesis/RemainderIntervals.lean)
bounds signed truncating remainder for an interval of possible divisors. Its
checked law preserves the zero-divisor exclusion and excepts no pair of
operands: `remainder_never_overflows` shows that a remainder of a
representable dividend by a nonzero divisor is representable, the least
32-bit integer by `-1` included.
The laws do not establish source-domain coverage or Rust correspondence.

[`BoundedMultiples`](https://github.com/GregoryGelfond/zetesis/blob/main/proofs/Zetesis/BoundedMultiples.lean)
identifies bounded values with zero truncating remainder as products of a positive
divisor and factors from the exact ceiling-to-floor interval.
`multiple_membership` connects this identity to finite interval enumeration,
including divisor one and empty intervals. Source totality, checked arithmetic
and executable posting selection remain separate obligations.

[`ChargeCadence`](https://github.com/GregoryGelfond/zetesis/blob/main/proofs/Zetesis/ChargeCadence.lean)
proves when a charged range crosses a periodic observation boundary and bounds
the number of charged operations until the next boundary. It does not model
wall-clock latency or concurrent cancellation flags.

These are useful mathematical components. Their coverage or arithmetic premises
do not prove that a particular Rust source cursor enumerates the required
bindings, that whole tuples are coalesced correctly, or that the machine obeys
the stated integer bounds. See [implementation correspondences](correspondence.md)
before interpreting a semantic law as an executable guarantee.
