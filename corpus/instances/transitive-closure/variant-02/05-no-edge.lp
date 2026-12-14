% Scenario 05: No edge, no pair.
% @expect sat
% @count 1
% @query yes { reachable_from(X,Y) } = { }
%
% Origin: constructed.
% Scale:  fixed, at no edge.
% Known:  by argument and by the definition.
% Rests on: instances/transitive-closure/variant-01/05-no-edge.lp.
%
% The case of scenario 05 of variant-01, for the encoding path by path. The
% answer sets are the same; the encoding says why.

#include "../../../domains/transitive-closure/variant-02.lp".
