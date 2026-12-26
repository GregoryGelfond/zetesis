# Reading the zetesis mathematical library

Start with the logical question, then follow the definitions and laws that answer
it. All linked Lean modules are in this package and imported by its checked
umbrella. These paths are a curated introduction; the [full module map](../README.md)
and [complete theorem index](../theorems.json) provide the inventory. Definitions
and theorem hypotheses are authoritative; prose is a reading aid.

| Question | Reading path |
| --- | --- |
| Which original input decisions justify a classical conflict row? | [Used reasons](used-reasons.md) explains complete cones, explicit original-theory premises, Boolean and aggregate hooks, the replay state a fresh pass need not reset (support cursors, publication, split ranking, first-touch neutral counters and witness stamps), the paged storage of their spans, and the boundary to Rust replay and resource handling. |
| When may ordered grounding rows be processed by several workers? | [Parallel grounding](parallel-grounding.md) composes exact ordered partitions, authenticated witness replay and fully bound singleton prefixes. Task completion, source ownership, typed failures and resource settlement remain Rust obligations; independent producer merging has separate complete read/write premises. |
| When may source activity reuse selected comparisons or selected rows? | [Producer-row reuse](producer-row-reuse.md) separates already-true comparison reuse from exact ordered row replay into current Activity. Neither law authenticates Rust joins, row owners, resources or failure order. |
| When may an arithmetic-undefined substitution be omitted? | [ArithmeticFamilies](../Zetesis/ArithmeticFamilies.lean) specifies completed-family admission and warnings: a zero divisor is omitted and warned of, a fatal failure refuses and an empty join is silent. Admission is the same however families are split or merged; a refusal can be read from a prefix and an admission cannot. In a conditional literal the instance stays under its condition, with a false consequent in a body and a true one in a head. The links of a comparison chain are separate comparisons: a false link decides the chain beside an undefined one. Concrete classification, family coverage and formula emission remain implementation obligations. |
| Can an aggregate be evaluated directly through the reduct? | [AggregateReduct](../Zetesis/AggregateReduct.lean) formalizes Ferraris Proposition 7: retain the original guard and evaluate the same guard over frozen eligibility. Whole-tuple grouping and concrete arithmetic remain separate obligations. |
| When can extrema use integer ranks? | [Ranked extrema](ranked-extrema.md) preserves every declared guard under an order-preserving finite quotient, including empty endpoints and arbitrary frozen interpretations. Typed comparison and partition construction remain separate obligations. |
| How can one row serve many min/max guards? | [Ordinal extrema](ordinal-extrema.md) proves the paired reduction and its witness cuts, including empty endpoints. |
| Can a weighted threshold replace its expanded formula? | [ThresholdReduct](../Zetesis/ThresholdReduct.lean) connects the nonnegative threshold recurrence to direct sums and complete-mask aggregate semantics, for original truth and arbitrary frozen interpretations. Concrete storage and propagation remain separate obligations. |
| Can one occurrence force a shared threshold condition? | [ThresholdOccurrence](../Zetesis/ThresholdOccurrence.lean) derives conservative forcing from one contribution and compatible lower/upper readings. Occurrence indices permit independent stale readings of aliased physical slots; the shader must establish each premise, including the selected occurrence's earlier reading and finite-width arithmetic. |
| When can aggregates justify an unsupported set? | [AggregateBodyWitnesses](../Zetesis/AggregateBodyWitnesses.lean) proves false aggregate reducts from contribution witnesses under a shared condition and removed atom set. It connects those witnesses to complete producer coverage without certifying Rust extraction. |
| When may threshold weights be divided by a common divisor? | [Threshold division](threshold-division.md) proves that dividing every weight by a positive common divisor and rounding each primitive threshold upward preserves original and arbitrary frozen truth. Signed bounds, finite-width arithmetic and executable normalization remain separate obligations. |
| Which bounded values have zero remainder? | [Bounded multiples](bounded-multiples.md) gives the exact finite factor interval for a positive divisor, including divisor one and empty intervals. Executable selection and source diagnostics remain separate obligations. |
| Can divisibility exclude a partial aggregate sum? | [Threshold residues](threshold-residues.md) confines every compatible sum to the known contribution plus a multiple of a divisor of the undecided coefficients. An empty intersection with the required interval refutes the region; a nonempty one does not prove realizability. |
| When does one aggregate threshold imply another? | [Threshold prefixes](threshold-prefixes.md) proves implication and contraposition for exact nonnegative prefix rows, in the original interpretation and its frozen reduct. These are consequences, not replacements of one formula by another. |
| When can a Boolean connective exchange threshold bounds? | [Threshold connectives](threshold-connectives.md) relates conjunction and disjunction to unit thresholds, including empty lists and membership-preserving normalization. It proves original satisfaction, leaving chain recognition and executable propagation as separate obligations. |
| When is parallel signed addition safe from intermediate overflow? | [AggregateRanges](../Zetesis/AggregateRanges.lean) bounds every mathematical intermediate sum by separate positive and negative carrier totals. The actual execution must preserve contribution occurrences and implement the admitted arithmetic. |
| When do total and group capacities imply stronger local bounds? | [PartitionCapacities](../Zetesis/PartitionCapacities.lean) separates the counting argument from the caller's coverage and theory-entailment premises. |
| What makes an interpretation an answer set? | [Ferraris](../Zetesis/Ferraris.lean): formula truth, the frozen reduct, minimality and their connection. |
| When may support guards be grouped by condition? | [FerrarisGuards](../Zetesis/FerrarisGuards.lean) freezes an arbitrary formula's truth through double negation. [SupportTransposition](../Zetesis/SupportTransposition.lean) then preserves whole guard families under exact incidence coverage, for arbitrary outer and tested interpretations and any unchanged surrounding theory. |
| When may all pair exclusions become one at-most-one constraint? | [PairwiseExclusions](../Zetesis/PairwiseExclusions.lean) derives the two-selected-index characterization of a unit threshold, then transports complete pair coverage through negative constraints to arbitrary frozen readings and unchanged context. Rust graph certification and source validation remain separate. |
| Does an executable finite checker implement that definition? | [Finite membership](finite-membership.md) constructs complete subinterpretation coverage and composes it with [computed reduct evaluation](reduct-evaluation.md), without an oracle-agreement premise. |
| How does a finite scan reach least normal closure? | [Executable closure](finite-closure.md) proves a sequential scan invariant, an explicit head-list bound and exact checks of the constraints and of the rules that remain in the reduct. |
| How are finite interpretations represented by machine words? | [Packed interpretations](packed-interpretations.md) proves zero initialization, insertion and numeric word export as a separate representation model. |
| How are indexed reads justified during reduct evaluation? | [Checked DAG evaluation](indexed-evaluation.md) connects admitted child, mask and root indices to completed satisfaction. |
| Can finite connectives read their children from an arena? | [OperandArena](../Zetesis/OperandArena.lean) connects checked spans to original and frozen truth. [OperandTable](../Zetesis/OperandTable.lean) proves original and paired original/reduct table evaluation. Missing reads remain incomplete; actual Rust storage and separate-pass correspondence remain unproved. |
| How does a binary counter establish subset coverage? | [Proper-subset counting](subset-counter.md) proves carry, maintained population and every proper-subinterpretation visit. |
| How does packed storage preserve normal closure? | [Packed closure](packed-closure.md) proves direct word initialization, frozen selection, sequential writes and the completed least consequence set. |
| What makes that packed closure an accepted answer? | [Packed acceptance](packed-acceptance.md) adds the constraint check and the check of agreement on the carrier, distinguishing seed admission from the premise that the carrier holds every atom under negation. |
| Does individual word export preserve membership? | [Packed-word iteration](packed-word-iterator.md) proves checked half-word reads, cursor progress, exact remaining output and exhaustion. |
| Does packed counting preserve complete subset coverage? | [Packed subsets](packed-subsets.md) derives selected coordinates and relates bit updates to the counter's semantic visits. |
| Is an early or fuel-limited membership verdict trustworthy? | [Streaming countermodel search](counter-search.md) proves completed verdicts exact; unfinished work remains distinct. |
| Does packed streaming preserve that decision? | [Packed streaming search](packed-counter-search.md) composes actual bit updates with checked queries and derives exact membership from structural inputs. |
| Do admission checks establish evaluator safety? | [Theory admission](theory-admission.md) derives node and root bounds from finite validation, with explicit word-count limits. |
| Why does least closure suffice for the normal-rule specialization? | The [normalized/Ferraris bridge](normal-ferraris.md) proves that both independent answer-set definitions coincide, then connects Ferraris membership to [Semantics](../Zetesis/Semantics.lean)'s least closure. [Iteration](../Zetesis/Iteration.lean) addresses bounded closure computation. |
| When does an original positive formula theory have one least answer set? | [Positive atomic-head theories](positive-theory.md) allows monotone And/Or bodies and positive cycles, while checking every original constraint. Its least consequences give an answer set exactly when those constraints hold. CSR execution and source completeness remain separate obligations. |
| Can positive producers coexist with arbitrary constraints? | [Constrained positive theories](constrained-positive.md) proves that satisfied constraints freeze to truth and supply no support. Exact original constraints filter the producers' least answer; a failed nonmonotone constraint does not rule out larger classical models. |
| When may founded closure resume from its own publication? | [PossibleFoundednessPublication](../Zetesis/PossibleFoundednessPublication.lean) preserves a completed positive least closure under erasure of absent atoms. Whole publication additionally covers every surviving cyclic head. Partial publication, ordinary propagation, owner authentication and uninterrupted false-event collection remain distinct implementation obligations. |
| Can stratified normal producers determine the answer directly? | [Stratified evaluation](stratified-evaluation.md) derives a unique staged result from signed rank conditions and connects it to reduct membership with arbitrary constraints. |
| When do positive definitions give a unique answer-set extension? | [TerminalDefinitions](../Zetesis/TerminalDefinitions.lean) separates base and derived atoms, retains every producer, and proves both directions through frozen-reduct minimality. The base theory may contain arbitrary formulas. |
| Can constraints be checked in bounded source chunks? | [Finite constraint streams](streamed-constraints.md) proves scan accounting, completed partition invariance and filtering of an arbitrary retained theory under complete source coverage and pointwise original evaluation. Pending work is not satisfaction. |
| When may a streamed constraint force a candidate atom? | [The consequence laws](streamed-consequences.md) preserve models and answer sets through signed unit decisions, conservative alias handling and finite progress; final original satisfaction and reduct checks remain required. |
| Can a streamed constraint reject an unfinished candidate region? | [Region refutation](streamed-constraints.md#refuting-a-region-before-it-becomes-a-candidate) proves that one authenticated sure-body witness excludes every original answer set in that region. A completed sufficient scan without a witness does not establish satisfaction. |
| Can one connective network represent every candidate's frozen reduct? | [Parametric reducts](parametric-reduct.md) retains authenticated original implication truth and tests proper subsets against all roots. Concrete CNF encoding, parameter reset and native search remain executable obligations. |
| When can scalar closure use only new row combinations? | [Delta rounds with completed history](delta-rounds.md) separates first-new occurrence coverage, previously published consequences and a whole-family constraint latch. Bootstrap, concrete row matching and completed execution remain explicit obligations. |
| May a closure round record heads as positions, and take a block of rows whole? | [RowSteps](../Zetesis/RowSteps.lean): marks under a position injective on a carrier of every derived head are exactly the new atoms and count them; the heads derived through an occurrence whose value no filter or gate reads are the heads of the rows its relation holds, at the same offset under a shared rank. The concrete index and the recognition of such rules are implementation obligations. |
| When may a constraint over a keyed value ask for one atom? | [KeyedConstraints](../Zetesis/KeyedConstraints.lean): a disequality over a keyed value fires exactly when the key's body holds and the demanded atom is absent; a digit and a carry solve their equation exactly as the truncating remainder and quotient; constraints that fire together on every answer set of the rest of the program replace one another. That the relation is keyed is a premise. |
| When may a fixed block lose repeated witnesses? | [Fixed witness constraints](fixed-witness-constraints.md) proves that complete projection of true fixed witnesses preserves whether any constraint body fires. Exact producer coverage, scope and typed source substitution remain premises. |
| When may the closure route's counter narrow its region by the program's two closures? | [Bounds](../Zetesis/Bounds.lean) proves that the iterated narrowing of the undecided region by its lower and upper closures keeps every accepted seed, that a constraint firing in a lower closure refutes the region, and that a held atom no seed of the region can derive refutes it. That the Rust closures are the least fixed points of the two readings remains a Rust obligation. |
| May a descendant read held and cut root coordinates without rebuilding owned atom sets? | [RegionBounds](../Zetesis/RegionBounds.lean) identifies exact partial lookup with the materialized selections and proves equality of both readings of whether a rule remains in the reduct, and of completed narrowing. Canonical root ordering, lookup correctness, completed-root coverage and decision commit remain Rust obligations. |
| How do regions cover the candidate space exactly? | [Search](../Zetesis/Search.lean) defines regions and the coverage tree whose `choose` parts a region into two disjoint regions, so that the leaves are exactly the accepted seeds of the root. |
| What is a partial interpretation, and which region is it? | [PartialInterpretation](../Zetesis/PartialInterpretation.lean) states the partial interpretation of Van Gelder, Ross and Schlipf, each atom true, false or undefined, and proves that its region is consistent and holds exactly the interpretations whose total partial interpretations extend it, that consistent regions and partial interpretations correspond one to one, and that extension is the precision order of regions. A region that is not consistent contains no interpretation. The Rust type's correspondence is an implementation obligation. |
| What may propagation conclude from a partial interpretation of a program of rules? | [WellFounded](../Zetesis/WellFounded.lean) states the well-founded operator of Van Gelder, Ross and Schlipf for the rules of [Semantics](../Zetesis/Semantics.lean), as the specification of the solver's negative propagation: the atoms that a rule derives, the unfounded sets, and the greatest unfounded set, which is the complement of the least set closed under the rules whose bodies are not false. An atom made true is not a seed of that set. The operator is monotone from every region, consistent or not, and loses no answer set, but it can drop what a region states. The narrowing joins its conclusions to the region and so keeps every decision: the narrowing is a refinement operator of the algebra, and a family of operators concludes at least as much when the narrowing leaves unchanged every region that the family leaves unchanged, consistent or not. Neither reads constraints. That premise is not proved of the Rust solver's propagation steps: a reference implementation for tests and that lemma are owed. |
| Where does the well-founded operator meet the membership check, and what is its least fixed point? | [WellFoundedModel](../Zetesis/WellFoundedModel.lean) proves that a total interpretation is a fixed point of the operator exactly when it is the least consequence set of its own reduct, so it is an answer set exactly when it is a fixed point that satisfies the constraints. The least fixed point, the well-founded model, is consistent for every program; every answer set extends it, and some interpretation that satisfies every rule with a head extends it. When it is total the program has at most one answer set: the model's interpretation, if that satisfies the constraints. [AlternatingFixpoint](../Zetesis/AlternatingFixpoint.lean) proves the model a fixed point of the narrowing by the reduct bounds of [Bounds](../Zetesis/Bounds.lean) and, for a program with no atom under `not not`, its least fixed point, the alternating fixpoint of Van Gelder. [The checked examples](../Zetesis/Examples/WellFounded.lean) exercise each definition on programs of one to three rules, and the operator of the next row on theories of one and two formulas, one of them with a false mark and a listed atomic choice. No correspondence with the Rust solver is proved. |
| Which atoms can a region still found when bodies are formulas? | [PossibleFoundednessOperator](../Zetesis/PossibleFoundednessOperator.lean) takes the least set of atoms closed, in a region, under the producers and atomic choices whose relaxed bodies may be true ([PossibleFoundedness](../Zetesis/PossibleFoundedness.lean)), with the formulas that the knowledge of [FormulaBounds](../Zetesis/FormulaBounds.lean) says fail as its false marks. It proves that this set, the possibly founded atoms, is closed and least, that a more precise region has fewer of them, and that they hold every answer set in the region when the producers and choices cover the theory's roots. So the operator that makes every other atom false is a refinement operator of the algebra, and a family of operators makes at least the same atoms false when the operator leaves unchanged every region that the family leaves unchanged, consistent or not. An atom made true is not a seed of the set. [WellFounded](../Zetesis/WellFounded.lean) builds the negative half of the well-founded operator in the same way for a program of rules; how the two compare on a program's translation is not proved, and no correspondence with the Rust founded pass is proved. |
| May a region of formula candidates be narrowed by its readings, and is a decided leaf a classical model? | [FormulaBounds](../Zetesis/FormulaBounds.lean) gives the sure and never readings of a formula under a region, the knowledge closed over the DAG, the support cut and the sole-support demand, and proves that a fully decided region no reading refutes is a classical model; [FormulaChains](../Zetesis/FormulaChains.lean), whose declarations are in the same namespace, lets a chain of one connective be read as one node by counters. |
| Why could the removed clause search narrow by classical consequence? | [FormulaRegions](../Zetesis/FormulaRegions.lean) reads the clause search as the coverage tree: propagation forces and cuts only classical consequences, a conflict refutes, and the reduct still decides every leaf. |
| Why does a covered query tree over a candidate's subsets prove stability? | [ReductRegions](../Zetesis/ReductRegions.lean) states the reduct's proper-subset query as a region tree under the candidate's mask: a leaf other than the candidate is a countermodel, a covered tree is stability, and the masked readings are the reduct's. |
| Why does a walk by several workers emit every accepted leaf once? | [Frontier](../Zetesis/Frontier.lean) proves that the pending regions, whoever holds each, and the leaves emitted are together a permutation of the tree's outputs after every step in any interleaving, so a walk that empties the frontier emits every accepted leaf once. |
| Can supported atoms retain their positions without enumerating every tuple of the carrier? | [GatePositions](../Zetesis/GatePositions.lean) relates the mixed-radix digit fold to lexicographic block offsets and bounds valid tuple offsets. Its subsequence law preserves original carrier positions. Completed support, Rust canonical ordering, checked arithmetic and program identity remain separate obligations. |
| What must canonical occurrence maps preserve? | Read [ModelSelections](../Zetesis/ModelSelections.lean), then [CanonicalCatalog](../Zetesis/CanonicalCatalog.lean): decoded selections survive normalization, valid-prefix extension and transfers that preserve decoded atoms. Equal raw IDs need not denote equal atoms. |
| Can a shared base and an appended suffix use separate lookup indexes? | [ClosedCatalog](../Zetesis/ClosedCatalog.lean) proves sound combined lookup and complete absence. Global uniqueness additionally identifies the exact returned position. |
| How do canonical constants compose with partial bindings? | [CanonicalTemplates](../Zetesis/CanonicalTemplates.lean) connects ordered substitution to decoding and [BindingScopes](../Zetesis/BindingScopes.lean)'s checked reads. The available identity domain is a premise; Rust must validate scope and prefix. |
| When do vocabulary coordinates identify and order atoms? | [CarrierCoordinates](../Zetesis/CarrierCoordinates.lean) separates decoder uniqueness, transported order and finite sparse selections. No full-carrier ordinal is required, and independent atom-row scopes remain distinct even with a shared vocabulary. |
| When does completed possible support cover answer sets? | [The support argument](source-support.md) separates an empty-delta closure result from the source-to-reduct projection premise. Minimality then places every answer-set atom inside the carrier; optional objective activity still does not establish realizability. |
| When may a fact-blocked rule be omitted? | [FactRejection](../Zetesis/FactRejection.lean) preserves original and arbitrary frozen-reduct satisfaction when the blocking fact remains in the theory. Preserving source-admission diagnostics is a separate obligation. |
| When may possible-support rounds visit only affected producers? | [Affected producer scheduling](producer-scheduling.md) requires complete positive-input registration, zero-input bootstrap and previously published old heads. It preserves original producer identities and possible-head closure without discharging final constraints. |
| When may dependency components close separately? | [ComponentClosure](../Zetesis/ComponentClosure.lean) proves Bekić’s least-closure decomposition and its dependency-ordered case. Completed producer history establishes final closure under exact read registration, settled inputs and publication; Rust scheduling and source monotonicity remain separate obligations. |
| Can source contributions share an arena? | [SourceContributions](../Zetesis/SourceContributions.lean) gives finite-chain uniqueness, preservation under changes to other entries, and per-atom append-order laws. Rust link mutation, origin ordering and resource accounting remain separate obligations. |
| When can grounding remain incomplete while work proceeds? | [LiftedBridge](../Zetesis/LiftedBridge.lean): sound intermediate stages and explicit final coverage premises for stable acceptance. |
| What permits a cheaper exact membership check? | [TightPlans](../Zetesis/TightPlans.lean), [TightBodyRecognition](../Zetesis/TightBodyRecognition.lean) and [CertifiedExecution](../Zetesis/CertifiedExecution.lean), with the [worked structured proof](certified-membership.md). |
| How do Boolean tables and producer reductions implement that certificate? | [TightEvaluation](../Zetesis/TightEvaluation.lean) proves the finite evaluator and support correspondence; [reading the argument](tight-evaluation.md) separates computed truth from unproved device transport. |
| What does complete batched enumeration require? | [BatchAccounting](../Zetesis/BatchAccounting.lean): proposal, pending work, exact classification and exhaustion under supplied coverage. |
| When does a retained collection represent the world view? | [WorldViews](../Zetesis/WorldViews.lean) composes original answer coverage, exact completed classification and complete capture. A sound prefix or complete optimal selection need not contain every original answer. |
| How do observations preserve that original family? | [Reading the observation laws](observations.md) separates complete bindings, enabled values, local quantifier order and original-model identity beside each display. |
| What does projected enumeration preserve? | [ProjectedAnswers](../Zetesis/ProjectedAnswers.lean) separates full representative membership, selected properties and complete key-image coverage. It does not identify representatives with the complete original family. |
| How can an observation recover a missing scalar? | [ObservationBindings](../Zetesis/ObservationBindings.lean) proves unique integer translation/reflection candidates and retains the complete bounded guard. Checked machine arithmetic remains a separate obligation. |
| Does publishing no answers establish UNSAT? | [Outcomes](../Zetesis/Outcomes.lean): completed semantic absence, sound delivery and a counterexample with no delivered records. |
| How can candidate feedback preserve the original problem? | [Feedback](../Zetesis/Feedback.lean), [ObjectiveBounds](../Zetesis/ObjectiveBounds.lean) and [SignedObjectiveBounds](../Zetesis/SignedObjectiveBounds.lean). |
| When may a newer bound replace an older one? | [ObjectiveBounds](../Zetesis/ObjectiveBounds.lean) preserves candidates and prior consequences under explicit logical strengthening, independently of permanent restrictions. |
| How can required choices strengthen an objective bound? | [RequiredChoiceCosts](../Zetesis/RequiredChoiceCosts.lean) partitions complete objective keys, sums required-group minima and selected residual costs, and preserves every candidate within a non-strict lexicographic incumbent bound. |
| Can an ordered adjacency row share contiguous storage? | [AdjacencyRows](../Zetesis/AdjacencyRows.lean) recovers the exact row and its ordered folds; the Rust offset builder remains a refinement obligation. |
| What must source transformations preserve? | [GroundGuards](../Zetesis/GroundGuards.lean), [UniversalConditionals](../Zetesis/UniversalConditionals.lean) and [FinitePools](../Zetesis/FinitePools.lean): original truth and frozen contexts under explicit coverage. |
| How do finite occurrences compose? | [Finite occurrence families](finite-occurrences.md) distinguishes whole-context products from unions of element-local instances. Shared coverage laws do not erase each consumer's quantifier order. |
| What does a conditional disjunct mean? | [Conditional heads](conditional-heads.md) derives original and frozen truth while keeping condition eligibility separate from positive head support. |
| What are the traps in otherwise plausible optimizations? | [Examples](../Zetesis/Examples.lean) and the counterexamples in [Feedback](../Zetesis/Feedback.lean): choices and candidate-relative reasoning matter. |
| How do finite source values and local alternatives preserve meaning? | [StructuralBindings](../Zetesis/StructuralBindings.lean) and [FiniteValues](../Zetesis/FiniteValues.lean) state matching/construction laws; [ConsequentAlternatives](../Zetesis/ConsequentAlternatives.lean) separates universal condition rows from their existential signed consequents. Compiler coverage and local scope remain explicit unproved bridges. |
| How may an aggregate result feed a universal conditional? | [ConditionalConsumers](../Zetesis/ConditionalConsumers.lean) retains the original equality, activation and complete local implications under every frozen interpretation. A proposed value is not an established aggregate result. |
| How does a weighted head separate permission from its bound? | [HeadMeasures](../Zetesis/HeadMeasures.lean) keeps the eligibility reduct in permission rules and numeric agreement in a candidate constraint. Numeric compilation and complete head carriers remain separate obligations. |
| What does a signed choice or aggregate operand contribute? | [SignedHeadElements](../Zetesis/SignedHeadElements.lean) preserves sign-aware atom keys, Boolean occurrences and complete tuple keys. It proves frozen signed activity, positive-only permission coalescing and contextual answer-set preservation through the existing unsigned laws. |
| Does a zero or missing contribution remove head permission? | [Neutral head contributions](head-contributions.md) separates measures from independent permissions, explains the original/frozen laws, and gives the declared missing-extremum extension with its conservation domain and explicit reference differences. |
| How do nonnumeric extrema retain that separation? | [OrderedHeadActivity](../Zetesis/OrderedHeadActivity.lean) uses an arbitrary logical value carrier and explicit ordered-selection laws. It retains signed activity, independent permission and the candidate/frozen aggregate guard. |
| When may a logical numeric-aggregate bound become a constant? | [OrderedBounds](../Zetesis/OrderedBounds.lean) requires comparison agreement across every tuple mask, then proves original/frozen replacement and contextual preservation. Classical truth in one candidate is insufficient for a body replacement. |
| How are resolved objective priorities kept correlated with weights? | [ObjectivePriorities](../Zetesis/ObjectivePriorities.lean) keeps both fields on one eligible row, distinguishes priority presence from model activation, and proves per-priority evaluation preserves cost vectors and optimum ties. The completed priority layout and source carrier remain explicit premises. |
| Can a retained zero-cost priority change optimality? | `ObjectivePriorities.zero_slot_comparison` and `zero_slot_optima` preserve ranking and all optimal answer sets when an always-zero slot is inserted at a fixed position. Whether a source row is always inactive remains a separate coverage and evaluation obligation. |
| How does an objective node table compute original truth? | [Reading the condition-table correspondence](objective-condition-table.md) follows the prefix invariant, backward-reference admission and last-node result. The mathematical representation law does not verify Rust indexing or source eligibility. |
| When do required tuples determine an aggregate's value? | [AggregateInvariants](../Zetesis/AggregateInvariants.lean) separates required, possible and actual tuple carriers. Optional zero contributions preserve sums; optional dominated values preserve extrema with explicit empty endpoints. The priority corollary retains complete eligibility and the same-row numeric-weight witness. |
| When does a whole work request preserve an imported receipt? | [Atomic admission](atomic-work.md) distinguishes complete acceptance from unchanged refusal, including a lower new limit and zero requests; it does not combine control observations or establish Rust overflow behavior. |
| How can a source ceiling restrict one shared work receipt? | [Scoped work receipts](scoped-work.md) explains the named admission and performed-prefix premises, nested settlement, current-account restoration and owning-source refusal. No unwind receipt or byte allowance is inferred. |
| How does interrupted native preparation retain its charged prefix? | [Native work and publication](native-work.md) composes admitted-prefix accounting with logical rollback and derives the fixed comparison reservation without assuming the total bound. Rust event extraction and storage ownership remain separate obligations. |
| What does a byte peak retain when the current total is refused? | [Byte-peak observation](byte-peak.md) separates the ceiling decision from the retained maximum, including zero, historical peaks above a new limit and successive receipts. |
| When must a charged operation observe control? | [ChargeCadence](../Zetesis/ChargeCadence.lean) proves the range decision and next-boundary coverage for a positive period; clocks, concurrent flags and runtime settlement remain separate. |
| What changes when a source measure can take several values? | [SourceMeasures](../Zetesis/SourceMeasures.lean) enumerates every selection between required and possible keys, proves actual-value coverage, singleton compatibility and the required-key count, sum and extremum forms, and filters complete objective rows without confusing source presence with answer activity. |
| How do equality columns preserve complete tuple matches? | [Typed relation columns](column-relations.md) explains dictionary round trips, correlated reconstruction, ordered selection and exact snapshot applicability. |
| Can table selection preserve positive source bindings? | [The binding-family argument](table-bindings.md) composes flat matcher necessity, exact row selection and finite joins while retaining each source/row occurrence and resulting binding. Completed support and fallible execution remain separate obligations. |
| May a join discard a locally matching row that cannot finish? | [Necessary domains and complete bindings](domain-bindings.md) requires conservative argument coverage and preserves the ordered complete continuations, including repeated results. Analyzer soundness and concrete scheduling remain separate obligations. |
| How do source producers propagate argument bounds? | [DomainProducers](../Zetesis/DomainProducers.lean) intersects mandatory input domains within a producer and unions alternative producers. Its transfer is monotone, and any closed upper bound covers finite recursive derivations. Source extraction and Rust fixed-point execution remain separate obligations. |
| When can domain filtering restrict candidates safely? | [Compatible answer-set completions](domain-contraction.md) connects singleton-distinctness and affine filtering to an unchanged theory under explicit recognition and activation premises. |
| Why does a finite comparison envelope preserve bindings? | [IntegerEnvelopes](../Zetesis/IntegerEnvelopes.lean) composes directed path and affine bounds, enumerates closed integer intervals and retains the original guard. Correlation is checked by that guard rather than asserted by the envelope. |
| How are negative anonymous consequents projected? | [ProjectedConditionals](../Zetesis/ProjectedConditionals.lean) places default negation after each complete existential witness projection and before the disjunction of source alternatives. It proves the finite-carrier bridge and distinguishes the different empty carriers. |
| When may the membership check narrow by parity and count rows of its own? | [Algebra](../Zetesis/Algebra.lean) `entailed_by_refutations` makes the patterns a sound subject cannot refute an over-approximation of a class's patterns, so rows holding on them are rows of the class, and `saturation_unit` cuts an atom whose holding reaches the candidate; [LearnedRegions](../Zetesis/LearnedRegions.lean) `guarded_row` admits a guard among a row's conditions; [AlgebraicRows](../Zetesis/AlgebraicRows.lean) `upper_of_clique`, `lower_of_cover` and `bounds_of_allowed` turn pairwise exclusions, covering pairs and allowed patterns into count bounds. Probing, the hull and the rows' installation remain Rust obligations. `LearnedRegions.row_under_unit` lets a row found under a guard the class cuts enter without that condition. |
| How can an application use the semantic bridge? | [The checked choices consumer](../Zetesis/Examples/Choices.lean) computes the guided tour candidate's least reduct closure and applies `NormalFerraris.ferraris_answer_set_iff_closure`. It establishes one answer set, not complete enumeration. |

The intended layering is: logical definitions → reusable semantic laws → justified
algorithmic specializations → representation and execution obligations. Existing
proofs do not yet close every arrow to Rust or GPU execution. A finite formula
law, for example, cannot establish that a source grounder supplied every required
instance merely because the law accepts a finite list.

The [proof convention](../STYLE.md) explains how substantial arguments should be
read and written. The [membership guide](certified-membership.md) works through
one complete proof using named claims and explicit assumptions. The library
contains both compact and expanded proofs; each statement and its hypotheses
remain the contract to inspect.

The execution extensions connect these paths to [signed singleton heads](../Zetesis/SingletonHeads.lean),
[constructor shape and extraction](../Zetesis/ConstructorPatterns.lean),
[checked scalar plans](../Zetesis/ScalarArithmetic.lean) and
[finite gate projection](../Zetesis/GateProjection.lean). Each module states its
unproved implementation correspondence explicitly.

[Signed remainder intervals](../Zetesis/RemainderIntervals.lean) bound truncating
remainder when both operands range over intervals. The separate checked law
retains the zero-divisor exclusion and the range check of the transfer's
endpoints, and excepts no pair of operands: a remainder of a representable
dividend never overflows. It does not establish that a source analysis supplied
sound operand bounds.

[Consuming positive arguments](../Zetesis/PositiveArguments.lean) extend the
finite-value path: exact checks filter supplied support rows without creating
bindings or atoms. Independent inputs and complete row coverage are premises;
Rust readiness, source/capture correspondence and resource completion remain
separate obligations.


Aggregate-producing source bounds and tuple-count heads connect
[AggregateBounds](../Zetesis/AggregateBounds.lean) with
[CountEligibility](../Zetesis/CountEligibility.lean): a proposed value retains its
original equality, and complete tuple/head correspondence retains every eligibility
formula. These are source-to-formula obligations, not permission to substitute
possible-support membership for logical truth.

[AssociativeWitnesses](../Zetesis/AssociativeWitnesses.lean) gives the original
satisfaction laws for shared conjunction and disjunction witnesses. A cut may
stop at compound conditions; repeated leaves do not weaken a unique remaining
witness. Coverage and containment transfer the corresponding row requirements.
The Rust traversal, identity checks and worklist remain separate obligations.

[CountHeadActivity](../Zetesis/CountHeadActivity.lean) removes the tuple/head
bijection premise from the semantic row-table description. Head permission
coalesces by atom; selected activity coalesces by the complete tuple. The older
bijection laws remain useful for optimizations that require their stronger
premise. [ObjectiveTransport](../Zetesis/ObjectiveTransport.lean) separately
transports completed presence carriers and model-relative objective activation.
Its premises do not establish a clingo-compatible priority layout from possible
support. Neither addition proves the concrete source compiler.

[WeightedHeadActivity](../Zetesis/WeightedHeadActivity.lean) reuses the independent
tuple carrier for signed sums. Its canonical formula agrees with direct numeric
selection, and its bound is evaluated only in the candidate. Identical complete
row sets preserve the whole group in context for the same key carrier. Concrete
signed lowering, source coverage and finite-width arithmetic remain separate
implementation obligations.

[EvaluationPrefix](../Zetesis/EvaluationPrefix.lean) specifies the live-prefix
invariant beneath reusable expression storage. Its `root_preservation` law
permits returning the final operation directly, preserving the reference plan's
last value or first error. [LazyRounds](../Zetesis/LazyRounds.lean)
specifies fresh source coverage and separate world truth beneath shared device
batches. Both are finite execution foundations. Their Rust memory, cursor and
shader correspondences remain explicit work; neither supplies a device certificate.

[ChoiceConsumers](../Zetesis/ChoiceConsumers.lean) and
[NegativeEligibility](../Zetesis/NegativeEligibility.lean) specialize those source
obligations to completed scalar filters and frozen negative eligibility.
[OptionalIndex](../Zetesis/OptionalIndex.lean) provides a representation law for
optional finite identities. [WorldMasks](../Zetesis/WorldMasks.lean) narrows source
coverage to bindings enabled in some immutable world while retaining per-world
truth checks. These are distinct proof layers: semantic coverage does not itself
verify a packed representation or concrete source traversal.

[OuterNegativeConsumers](../Zetesis/OuterNegativeConsumers.lean) keeps negative
tests over completed values tied to the frozen candidate and supplied complete
projection families. [OuterRanges](../Zetesis/OuterRanges.lean) preserves the
association between a completed outer value, its finite integer range and each
original/frozen clause. Both make source binding and coverage assumptions visible
instead of treating a proposed value as a logical conclusion.

[ProjectedConditionals](../Zetesis/ProjectedConditionals.lean) composes those
negative projection laws with [ConsequentAlternatives](../Zetesis/ConsequentAlternatives.lean).
Every condition remains in its implication. When all consequent alternatives
have candidate-only frozen truth, the complete conditional does too; that is an
explicit hypothesis, not a law about arbitrary positive consequents. One empty
anonymous witness family, no source alternatives and no condition rows have
different meanings. Source enumeration must establish which complete carrier was
supplied before the logical laws apply.

[OrderedHeadActivity](../Zetesis/OrderedHeadActivity.lean) separates complete tuple
keys from their first logical values. Canonical extrema evaluate the selected
values in the candidate and again over frozen activity; the surrounding head
bound is candidate-only. The efficient predicate-witness law assumes the relevant
ordered-selection equation, so using it with Rust's term comparator requires an
independent correspondence argument. These laws operate on complete values. [HeadContributions](../Zetesis/HeadContributions.lean)
adds the declared neutral-missing-value projection before that reduction, with
independent permissions and a [documented conservation domain](head-contributions.md).

[JoinFrames](../Zetesis/JoinFrames.lean) follows the world-membership path into a
finite execution schedule: reset the root, overwrite each child, then use it as
the next parent. Its resulting membership is independent of old frame contents.
This permits a mathematical storage-reuse argument while leaving packed Rust
storage, exact allocation accounting and physical GPU correspondence explicit.

[AggregateDependencies](../Zetesis/AggregateDependencies.lean) continues the
outer-value path through complete families indexed by predecessor rows. Its
coverage laws compose without treating proposed values as realized aggregate
results; original activation and every equality remain in frozen clauses.
Its `Reuse` layer retains one preceding parent frame, successful carrier and
cursor. Restart rereads both projections and resets the complete carrier on a
hit. A finite traversal agrees exactly with rebuilding from the fixed support,
including order, parent association and typed failures, and emits the same
clauses. The separate `SupportReuse.reuse_exact` law coalesces consecutive
completed observations under sufficient projections, preserving possible-head
union and the defined flag/first-zero diagnostic. This support observation does
not retain formula-witness multiplicity. Source scheduling, dependency extraction, concrete carrier completeness,
Rust cursor behavior and resource accounting remain unproved bridges.

[BinaryWatch](../Zetesis/BinaryWatch.lean) is a small algorithmic specialization:
two distinct positions exhaust a binary clause, leaving no replacement to find.
The mathematical result requires valid distinct watches.

[TernaryWatch](../Zetesis/TernaryWatch.lean) identifies the sole remaining position
of a three-position clause. `replacement_exact` proves that any covering scan
and one availability test there return the same replacement. Valid distinct
watches and a fixed availability predicate are explicit premises. The clause
search whose watch registry these laws described has been removed; the laws
remain as statements.
