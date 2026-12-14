% Scenario 04: A cycle kept whole.
% @expect sat
% @count 1
% @answer-set { kept(1,2), kept(2,3), kept(3,4), kept(4,5), kept(5,1) }
%
% Origin: constructed.
% Scale:  n, the number of vertices. At every n there is one answer, which
%         keeps all n edges; the one shown is that of n = 5.
% Known:  by argument and by the definition.
%
% Vertex 1 must be reachable from itself. One edge leaves each vertex, so a
% path from 1 follows the cycle, and it is back at 1 only after every edge.
% So every edge is kept.
%
% The two forms are far apart on a cycle. At size n the ground program has
% n * n instances of the recursive rule, where that of variant-04 has
% n * n * n. Variant-04 says what that costs clingo.

#include "../../../domains/transitive-closure/variant-03.lp".
#include "../../../shared/graphs/cycle.lp".

#const n = 5.

wanted(1, 1).
