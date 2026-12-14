% Scenario 06: Every edge of a complete graph is a wanted pair.
% @expect sat
% @count 1024
%
% Origin: constructed.
% Scale:  n, the number of vertices. At every n there are 2^((n-1)(n-2)/2)
%         answer sets; the count is that of n = 6.
% Known:  by argument and by the definition.
%
% An edge leads from every vertex to every greater one, and every pair that
% has an edge is wanted. A path leads only to a greater vertex, so the one
% path from a vertex to the next is their edge: these n - 1 edges are kept.
% They join every wanted pair. Each of the other edges is free, and there are
% n(n-1)/2 - (n-1) = (n-1)(n-2)/2 of them.
%
% Every path here is an edge, so the form of the rule saves nothing: this
% variant too has an instance of its recursive rule for each X < Y < Z,
% n(n-1)(n-2)/6 of them.

#include "../../../domains/transitive-closure/variant-03.lp".
#include "../../../shared/graphs/complete.lp".

#const n = 6.

wanted(X, Y) :- edge(X, Y, _).
