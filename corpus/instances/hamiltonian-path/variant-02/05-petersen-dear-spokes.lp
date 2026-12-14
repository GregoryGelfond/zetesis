% Scenario 05: The cheapest paths through the Petersen graph with dear spokes.
% @expect sat
% @cost { 13 }
% @count optimal 2
% @optimal { next(o1,o2), next(o2,i2), next(i2,i4), next(i4,i1), next(i1,i3),
%            next(i3,i5), next(i5,o5), next(o5,o4), next(o4,o3) }
% @optimal { next(o1,o5), next(o5,o4), next(o4,i4), next(i4,i1), next(i1,i3),
%            next(i3,i5), next(i5,i2), next(i2,o2), next(o2,o3) }
%
% Origin: written.
% Scale:  fixed, at 10 vertices and 15 edges.
% Known:  by argument.
% Rests on: instances/hamiltonian-path/variant-01/02-cycle-neighbors.lp.
%
% An edge of the outer cycle or of the star costs 1, and a spoke costs 3. A
% path from o1 to o3 begins and ends outside and visits the inner vertices, so
% it takes two spokes or four. With two it has seven other edges and costs
% 13; with four it costs 17.
%
% With two spokes the path goes round the outer cycle from o1, crosses, visits
% all five inner vertices, crosses back, and goes round the outer cycle to o3.
% So the outer vertices come in two stretches of the outer cycle: one from
% o1, and the rest, which must end in o3. The path walks a stretch from one of
% its ends to the other. The first stretch is o1 alone, o1 o2, o1 o5 or
% o1 o5 o4. After o1 alone the rest is o2 .. o5, and after o1 o5 it is
% o2 o3 o4: o3 is in the middle of both, so neither ends in o3. That leaves
% o1 o2 with o5 o4 o3, and o1 o5 o4 with o2 o3. The inner vertices are visited
% round the star, a cycle of five, from one neighbor to the other: the long
% way, in one way (scenario 02 of variant-01). Both crossings fit: i2 and i5
% are neighbors in the star, and so are i4 and i2.

#include "../../../domains/hamiltonian-path/variant-02.lp".
#include "../../../shared/graphs/petersen.lp".

% The outer cycle and the star are cheap, and the spokes are dear.
cost(o1, o2, 1; o2, o3, 1; o3, o4, 1; o4, o5, 1; o5, o1, 1).
cost(i1, i3, 1; i3, i5, 1; i5, i2, 1; i2, i4, 1; i4, i1, 1).
cost(o1, i1, 3; o2, i2, 3; o3, i3, 3; o4, i4, 3; o5, i5, 3).

start(o1).
end(o3).
