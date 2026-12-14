% Instance 08: A given plan for three of each that loses a missionary on the
% way.
% @expect unsat
%
% One missionary crosses alone and comes back; the eleven crossings of a plan
% follow. While he is away the two missionaries left behind are outnumbered,
% and once a missionary has been eaten the goal cannot hold. Every crossing
% given is possible, so only the law on being outnumbered refuses this plan.

#include "../../../domains/missionaries-and-cannibals/variant-01.lp".

size(3).

capacity(2).

#const crossings = 13.

horizon(crossings).

% The plan to verify.
plan(cross(1,0), 0).
plan(cross(1,0), 1).
plan(cross(1,1), 2).
plan(cross(1,0), 3).
plan(cross(0,2), 4).
plan(cross(0,1), 5).
plan(cross(2,0), 6).
plan(cross(1,1), 7).
plan(cross(2,0), 8).
plan(cross(0,1), 9).
plan(cross(0,2), 10).
plan(cross(0,1), 11).
plan(cross(0,2), 12).
