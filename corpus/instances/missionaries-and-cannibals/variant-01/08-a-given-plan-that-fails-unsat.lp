% Instance 08: A given first crossing for three of each that loses a
% missionary.
% @expect unsat
%
% One missionary crosses alone, and the two left behind are outnumbered. Once
% a missionary has been eaten no crossing reaches the goal, so there is no
% answer set.

#include "../../../domains/missionaries-and-cannibals/variant-01.lp".

size(3).

capacity(2).

#const crossings = 11.

horizon(crossings).

% The plan to verify.
plan(cross(1,0), 0).
