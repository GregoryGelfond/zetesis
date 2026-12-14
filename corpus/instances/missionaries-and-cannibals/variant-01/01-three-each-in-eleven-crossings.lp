% Instance 01: Three missionaries and three cannibals, a boat for two, at most
% eleven crossings.
% @expect sat
% @count 4
% @answer-set { occurs_at(cross(1,1),0), occurs_at(cross(1,0),1),
%               occurs_at(cross(0,2),2), occurs_at(cross(0,1),3),
%               occurs_at(cross(2,0),4), occurs_at(cross(1,1),5),
%               occurs_at(cross(2,0),6), occurs_at(cross(0,1),7),
%               occurs_at(cross(0,2),8), occurs_at(cross(0,1),9),
%               occurs_at(cross(0,2),10) }
% @answer-set { occurs_at(cross(1,1),0), occurs_at(cross(1,0),1),
%               occurs_at(cross(0,2),2), occurs_at(cross(0,1),3),
%               occurs_at(cross(2,0),4), occurs_at(cross(1,1),5),
%               occurs_at(cross(2,0),6), occurs_at(cross(0,1),7),
%               occurs_at(cross(0,2),8), occurs_at(cross(1,0),9),
%               occurs_at(cross(1,1),10) }
% @answer-set { occurs_at(cross(0,2),0), occurs_at(cross(0,1),1),
%               occurs_at(cross(0,2),2), occurs_at(cross(0,1),3),
%               occurs_at(cross(2,0),4), occurs_at(cross(1,1),5),
%               occurs_at(cross(2,0),6), occurs_at(cross(0,1),7),
%               occurs_at(cross(0,2),8), occurs_at(cross(0,1),9),
%               occurs_at(cross(0,2),10) }
% @answer-set { occurs_at(cross(0,2),0), occurs_at(cross(0,1),1),
%               occurs_at(cross(0,2),2), occurs_at(cross(0,1),3),
%               occurs_at(cross(2,0),4), occurs_at(cross(1,1),5),
%               occurs_at(cross(2,0),6), occurs_at(cross(0,1),7),
%               occurs_at(cross(0,2),8), occurs_at(cross(1,0),9),
%               occurs_at(cross(1,1),10) }
%
% Eleven crossings are the fewest (instance 02), and four plans have eleven:
% the first crossing and the last each have two forms, and the middle is
% forced.

#include "../../../domains/missionaries-and-cannibals/variant-01.lp".

size(3).

capacity(2).

#const crossings = 11.

horizon(crossings).
