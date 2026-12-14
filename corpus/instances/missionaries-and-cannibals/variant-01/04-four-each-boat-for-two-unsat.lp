% Instance 04: Four of each and a boat for two: no plan of at most twenty
% crossings.
% @expect unsat
%
% With four of each a boat for two is too small at any horizon: the states
% that can be reached without loss do not include the goal. The instance
% claims it for twenty crossings.

#include "../../../domains/missionaries-and-cannibals/variant-01.lp".

size(4).

capacity(2).

#const crossings = 20.

horizon(crossings).
