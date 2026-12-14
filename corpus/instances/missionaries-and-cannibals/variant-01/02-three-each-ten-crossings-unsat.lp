% Instance 02: Three of each and a boat for two: no plan of at most ten
% crossings.
% @expect unsat
%
% The fewest crossings are eleven: the count is clingo's, and it agrees with
% the puzzle's known answer.

#include "../../../domains/missionaries-and-cannibals/variant-01.lp".

size(3).

capacity(2).

#const crossings = 10.

horizon(crossings).
