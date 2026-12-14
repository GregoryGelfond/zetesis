% Scenario 02: A line kept whole.
% @expect sat
% @count 1
% @answer-set { kept(1,2), kept(2,3), kept(3,4), kept(4,5) }
%
% Origin: constructed.
% Scale:  n, the number of vertices. At every n there is one answer, which
%         keeps all n - 1 edges; the one shown is that of n = 5.
% Known:  by argument and by the definition.
%
% The last vertex must be reachable from the first. Every edge leads from a
% vertex to the next, so the one path from 1 to n takes every edge, and every
% edge is kept.
%
% This is the case to time against variant-04: it has one answer at every
% size. At size n the ground program has an instance of the recursive rule
% for each X and Z with X + 1 < Z, (n-1)(n-2)/2 of them.

#include "../../../domains/transitive-closure/variant-03.lp".
#include "../../../shared/graphs/line.lp".

#const n = 5.

wanted(1, n).
