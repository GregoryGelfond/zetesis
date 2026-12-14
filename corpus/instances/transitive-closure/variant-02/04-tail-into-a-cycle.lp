% Scenario 04: A tail that leads into a cycle.
% @expect sat
% @count 1
% @answer-set { reachable_from(a,b), reachable_from(a,c), reachable_from(b,b),
%               reachable_from(b,c), reachable_from(c,b), reachable_from(c,c) }
%
% Origin: constructed.
% Scale:  fixed, at 3 vertices and 3 edges.
% Known:  by argument and by the definition.
% Rests on: instances/transitive-closure/variant-01/04-tail-into-a-cycle.lp.
%
% The case of scenario 04 of variant-01, for the encoding path by path. The
% answer sets are the same; the encoding says why.

#include "../../../domains/transitive-closure/variant-02.lp".

edge(a, b, 1; b, c, 1; c, b, 1).
