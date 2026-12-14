% Instance 07: A given plan of eleven crossings for three of each reaches the
% goal.
% @expect sat
% @count 1
% @answer-set { occurs_at(cross(0,2),0), occurs_at(cross(0,1),1),
%               occurs_at(cross(0,2),2), occurs_at(cross(0,1),3),
%               occurs_at(cross(2,0),4), occurs_at(cross(1,1),5),
%               occurs_at(cross(2,0),6), occurs_at(cross(0,1),7),
%               occurs_at(cross(0,2),8), occurs_at(cross(0,1),9),
%               occurs_at(cross(0,2),10) }
%
% The instance states the eleven crossings as facts. The planning module then
% has nothing to choose: the program has an answer set exactly when the
% crossings are possible in turn, no one is eaten, and everyone ends on the
% far bank.

#include "../../../domains/missionaries-and-cannibals/variant-01.lp".

size(3).

capacity(2).

horizon(11).

% The plan to verify.
occurs_at(cross(0,2),0).
occurs_at(cross(0,1),1).
occurs_at(cross(0,2),2).
occurs_at(cross(0,1),3).
occurs_at(cross(2,0),4).
occurs_at(cross(1,1),5).
occurs_at(cross(2,0),6).
occurs_at(cross(0,1),7).
occurs_at(cross(0,2),8).
occurs_at(cross(0,1),9).
occurs_at(cross(0,2),10).
