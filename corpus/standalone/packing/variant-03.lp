% Ready when every item needed is packed, what is needed hanging on readiness.
% @expect sat
% @count 7
% @answer-set { ready }
% @answer-set { ready, packed(map), needed(map) }
% @answer-set { ready, packed(tent), needed(tent) }
% @answer-set { ready, packed(map), packed(tent), needed(map), needed(tent) }
% @answer-set { needed(map), needed(tent) }
% @answer-set { packed(map), needed(map), needed(tent) }
% @answer-set { packed(tent), needed(map), needed(tent) }
%
% Origin: constructed.
% Scale:  fixed, at two items.
% Known:  by argument.
%
% The items of variant-01. Which are packed is chosen. Until one is ready every
% item is needed, and once one is ready the items packed are; one is ready when
% every item needed is packed. The condition needed(I) of packed(I) : needed(I)
% depends on ready, the head of its rule, through the second rule for needed.
% For such a condition clingo's grounder writes a disjunctive rule for each
% item: an atom of its own, or needed(I), where the item is packed. The atom is
% made true, as in variant-01, where the item is packed or is not needed, and
% ready holds when the atoms of both items do. The grounder writes no such rule
% where the condition is chosen, as in variant-01, or depends on the head only
% through default negation. So the ground program has disjunctive rules,
% though the text has none.
%
% The answer sets, by the reduct for a candidate. The condition of an item
% reads: if it is needed, it is packed. Let P be the items packed. With ready
% in the candidate, the first rule for needed goes from the reduct and the
% second makes needed the items of P; then every condition holds: for an item
% of P, packed(I) is a fact of the reduct, and for another item the reduct of
% its condition, false implying false, is true. So ready follows, and needed
% for the items of P: the least model is the candidate, an answer set for each
% of the four choices of P. Without ready, the first rule makes every item
% needed and the second needs ready. Where an item is not packed, the
% candidate holds its condition false, so the reduct of the condition is false
% and ready does not follow: the candidate is an answer set for each of the
% three choices of P that leave an item out. Where both items are packed,
% every condition holds in the reduct and ready follows, so the candidate
% without ready is not its least model. No other candidate is an answer set:
% with ready or without it, the items needed are fixed as said. Seven.

% item(I): I is an item.
item(map; tent).

% packed(I): item I is packed. Any items may be.
{ packed(I) : item(I) }.

% needed(I): item I is needed. Until one is ready every item is; once one is
% ready, the items packed are.
needed(I) :- item(I), not ready.
needed(I) :- packed(I), ready.

% ready: every item needed is packed.
ready :- packed(I) : needed(I).

#show ready/0.
#show needed/1.
#show packed/1.
