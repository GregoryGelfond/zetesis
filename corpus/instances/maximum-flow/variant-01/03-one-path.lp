% Scenario 03: One path of two edges.
% @expect sat
% @count 3
% @cost { -2 }
% @count optimal 1
% @answer-set optimal { flow(s,a,2), flow(a,t,2) }
%
% Origin: constructed.
% Scale:  fixed, at 3 vertices and 2 edges.
% Known:  by argument and by the definition.
%
% The source reaches a by an edge of 3, and a reaches the sink by an edge of 2.
% What enters a leaves it, so the two edges carry one amount, at most 2: the
% flows of 0, 1 and 2 are the three answer sets, and the flow of 2 the one
% optimal answer set.

#include "../../../domains/maximum-flow/variant-01.lp".

vertex(s; a; t).

source(s).
sink(t).

edge(s, a, 3; a, t, 2).
