% Instance 03: A given plan for the family of five that cannot be carried out.
% @expect unsat
%
% The plan of instance 02, with its second crossing given to a person who is
% still at the near end while the torch is at the far end. An action that the
% laws make impossible and that is stated to occur is a contradiction, so
% there is no answer set.

#include "../../../domains/bridge-crossing/variant-01.lp".

#const crossings = 9.

horizon(crossings).

person(p1; p2; p3; p4; p5).

crossing_time(p1,1; p2,6; p3,3; p4,8; p5,12).

% The plan to verify.
plan(cross(p1,p2), 0).
plan(cross(p3,p3), 1).
plan(cross(p1,p3), 2).
plan(cross(p3,p3), 3).
plan(cross(p4,p5), 4).
plan(cross(p1,p1), 5).
plan(cross(p1,p3), 6).
