% Scenario 06: Every edge of a complete graph is a wanted pair.
% @expect sat
% @count 1024
%
% Origin: constructed.
% Scale:  n, the number of vertices. At every n there are 2^((n-1)(n-2)/2)
%         answer sets; the count is that of n = 6.
% Known:  by argument and by the definition.
% Rests on: instances/transitive-closure/variant-03/06-complete-every-pair.lp.
%
% The case of scenario 06 of variant-03, for the encoding path by path. The
% answer sets are the same; the encoding says why.
%
% Every path here is an edge, so the form of the rule costs nothing more:
% variant-03 too has an instance of its recursive rule for each X < Y < Z,
% n(n-1)(n-2)/6 of them.

#include "../../../domains/transitive-closure/variant-04.lp".
#include "../../../shared/graphs/complete.lp".

#const n = 6.

wanted(X, Y) :- edge(X, Y, _).
