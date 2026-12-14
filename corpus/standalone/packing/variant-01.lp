% Ready to leave when every item needed is packed, what is needed chosen.
% @expect sat
% @count 9
% @answer-set { ready, needed(map), packed(map) }
% @answer-set { ready, packed(tent) }
% @answer-set { ready, needed(map), needed(tent), packed(map), packed(tent) }
%
% Origin: constructed.
% Scale:  fixed, at two items.
% Known:  by argument and by the definition.
%
% Two items, a map and a tent. Which are needed is chosen, and which are
% packed; one is ready when every item needed is packed, and one must be ready.
% The condition of packed(I) : needed(I) is on a chosen atom, so the grounder
% cannot decide it: for each item it makes an atom of its own that two rules
% make true, one where the item is packed and one where it is not needed, and
% ready holds when all of these atoms do. So ready holds where no item needed
% is left out, and so where nothing is needed. Each item is either
% not needed, and packed or not, or needed and packed: three ways for each of
% the two, and nine answer sets.

% item(I): I is an item.
item(map; tent).

% needed(I), packed(I): item I is needed; it is packed. Any items may be.
{ needed(I) : item(I) }.
{ packed(I) : item(I) }.

% ready: every item needed is packed.
ready :- packed(I) : needed(I).

% One is ready.
:- not ready.

#show ready/0.
#show needed/1.
#show packed/1.
