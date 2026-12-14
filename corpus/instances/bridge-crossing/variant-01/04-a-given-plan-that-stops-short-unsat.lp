% Instance 04: A given plan for the family of five that stops one crossing
% before the goal.
% @expect unsat
%
% The six crossings given are the first six of an optimal plan. With a plan
% given no other action occurs, so two people stay at the near end and there
% is no answer set.

#include "../../../domains/bridge-crossing/variant-01.lp".

#const crossings = 9.

horizon(crossings).

person(p1; p2; p3; p4; p5).

crossing_time(p1,1; p2,6; p3,3; p4,8; p5,12).

% The plan to verify.
plan(cross(p1,p2), 0).
plan(cross(p1,p1), 1).
plan(cross(p1,p3), 2).
plan(cross(p3,p3), 3).
plan(cross(p4,p5), 4).
plan(cross(p1,p1), 5).
