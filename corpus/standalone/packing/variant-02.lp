% One of the items needed is packed, what is needed chosen.
% @expect sat
% @count 4
% @answer-set { needed(map), packed(map) }
% @answer-set { needed(tent), packed(tent) }
% @answer-set { needed(map), needed(tent), packed(map) }
% @answer-set { needed(map), needed(tent), packed(tent) }
%
% Origin: constructed.
% Scale:  fixed, at two items.
% Known:  by argument.
%
% The items of variant-01. Which are needed is chosen, and one of the items
% needed is packed: the head packed(I) : needed(I) is the disjunction of
% packed(I) over the items needed. Its condition is on a chosen atom, so the
% grounder cannot decide over which items the disjunction ranges: it writes a
% disjunction with an element for each item, an atom of its own that stands
% for the item packed and needed. Where nothing is needed the disjunction is
% empty and false, and the rule, which has no body, is violated: no answer set
% needs nothing. Where items are needed, a candidate that packs one of them
% satisfies the rule, and one that packs anything more, needed or not, is not
% a minimal model of its reduct, as the candidate that packs only one of those
% needed satisfies the reduct too; and a candidate that packs exactly one item
% needed is an answer set, since without that item the rule fails. So an
% answer set packs exactly one item needed: one answer set needs the map
% alone, one the tent alone, and two need both. Four.

% item(I): I is an item.
item(map; tent).

% needed(I): item I is needed. Any items may be.
{ needed(I) : item(I) }.

% packed(I): item I is packed. One of the items needed is.
packed(I) : needed(I).

#show needed/1.
#show packed/1.
