% Scenario 05: Pairs that rest on each other do not hold.
% @expect sat
% @count 2
% @answer-set { kept(a,b), kept(b,c) }
% @answer-set { kept(a,b), kept(b,a), kept(b,c) }
%
% Origin: constructed.
% Scale:  fixed, at 3 vertices and 3 edges.
% Known:  by argument and by the definition.
%
% Edges lead from a to b, from b back to a and from b to c, and c must be
% reachable from a. The one edge out of a and the one edge into c are both
% needed, so both are kept; together they are a path from a to c. The edge
% from b back to a is free: two answers.
%
% Keep the cycle, the two edges between a and b, and not the edge to c. Then
% nothing gives the pair (a,c) but the recursive rule from the pair (b,c),
% and nothing gives the pair (b,c) but the recursive rule from the pair
% (a,c). Neither step can be taken first. A pair that follows only from
% itself does not hold in an answer set, so neither pair holds, and this set
% is no answer. A solver that lets the two pairs hold each other up takes it
% for one.

#include "../../../domains/transitive-closure/variant-03.lp".

edge(a, b, 1; b, a, 1; b, c, 1).
wanted(a, c).
