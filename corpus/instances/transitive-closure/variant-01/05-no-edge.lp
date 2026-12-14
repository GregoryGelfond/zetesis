% Scenario 05: No edge, no pair.
% @expect sat
% @count 1
% @query yes { reachable_from(X,Y) } = { }
%
% Origin: constructed.
% Scale:  fixed, at no edge.
% Known:  by argument and by the definition.
%
% No edge is given, so no rule has a body that holds and nothing is derived.
% The one answer set is empty.

#include "../../../domains/transitive-closure/variant-01.lp".
