% Instance 02: A given plan for the family of five takes 29 units of time.
% @expect sat
% @cost { 29 }
% @count optimal 1
% @optimal { occurs_at(cross(p1,p2),0), occurs_at(cross(p1,p1),1),
%            occurs_at(cross(p1,p3),2), occurs_at(cross(p3,p3),3),
%            occurs_at(cross(p4,p5),4), occurs_at(cross(p1,p1),5),
%            occurs_at(cross(p1,p3),6) }
%
% The instance states the seven crossings of one optimal plan as facts. The
% planning module then has nothing to choose: the one answer set is the plan,
% and its cost is the plan's total time.

#include "../../../domains/bridge-crossing/variant-01.lp".

#const crossings = 9.

horizon(crossings).

person(p1; p2; p3; p4; p5).

crossing_time(p1,1; p2,6; p3,3; p4,8; p5,12).

% The plan to verify.
occurs_at(cross(p1,p2),0).
occurs_at(cross(p1,p1),1).
occurs_at(cross(p1,p3),2).
occurs_at(cross(p3,p3),3).
occurs_at(cross(p4,p5),4).
occurs_at(cross(p1,p1),5).
occurs_at(cross(p1,p3),6).
