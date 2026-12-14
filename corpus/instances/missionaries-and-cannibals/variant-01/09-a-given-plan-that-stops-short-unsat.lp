% Instance 09: A given plan for three of each that stops one crossing before
% the goal.
% @expect unsat
%
% The ten crossings given are the first ten of a plan of eleven. With a plan
% given no other action occurs, so the last two never cross and there is no
% answer set.

#include "../../../domains/missionaries-and-cannibals/variant-01.lp".

size(3).

capacity(2).

#const crossings = 11.

horizon(crossings).

% The plan to verify.
plan(cross(1,1), 0).
plan(cross(1,0), 1).
plan(cross(0,2), 2).
plan(cross(0,1), 3).
plan(cross(2,0), 4).
plan(cross(1,1), 5).
plan(cross(2,0), 6).
plan(cross(0,1), 7).
plan(cross(0,2), 8).
plan(cross(0,1), 9).
