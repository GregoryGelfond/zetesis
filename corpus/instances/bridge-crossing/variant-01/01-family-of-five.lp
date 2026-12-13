% Instance 01: A family of five, with crossing times 1, 3, 6, 8 and 12, and at
% most nine crossings.
% @expect sat
% @cost { 29 }
% @count optimal 8
% @optimal { occurs_at(cross(p1,p2),0), occurs_at(cross(p1,p1),1), occurs_at(cross(p1,p3),2), occurs_at(cross(p1,p1),3), occurs_at(cross(p4,p5),4), occurs_at(cross(p3,p3),5), occurs_at(cross(p1,p3),6) }
% @optimal { occurs_at(cross(p1,p2),0), occurs_at(cross(p1,p1),1), occurs_at(cross(p1,p3),2), occurs_at(cross(p3,p3),3), occurs_at(cross(p4,p5),4), occurs_at(cross(p1,p1),5), occurs_at(cross(p1,p3),6) }
% @optimal { occurs_at(cross(p1,p3),0), occurs_at(cross(p1,p1),1), occurs_at(cross(p1,p2),2), occurs_at(cross(p1,p1),3), occurs_at(cross(p4,p5),4), occurs_at(cross(p3,p3),5), occurs_at(cross(p1,p3),6) }
% @optimal { occurs_at(cross(p1,p3),0), occurs_at(cross(p1,p1),1), occurs_at(cross(p1,p2),2), occurs_at(cross(p3,p3),3), occurs_at(cross(p4,p5),4), occurs_at(cross(p1,p1),5), occurs_at(cross(p1,p3),6) }
% @optimal { occurs_at(cross(p1,p3),0), occurs_at(cross(p1,p1),1), occurs_at(cross(p4,p5),2), occurs_at(cross(p3,p3),3), occurs_at(cross(p1,p2),4), occurs_at(cross(p1,p1),5), occurs_at(cross(p1,p3),6) }
% @optimal { occurs_at(cross(p1,p3),0), occurs_at(cross(p1,p1),1), occurs_at(cross(p4,p5),2), occurs_at(cross(p3,p3),3), occurs_at(cross(p1,p3),4), occurs_at(cross(p1,p1),5), occurs_at(cross(p1,p2),6) }
% @optimal { occurs_at(cross(p1,p3),0), occurs_at(cross(p3,p3),1), occurs_at(cross(p4,p5),2), occurs_at(cross(p1,p1),3), occurs_at(cross(p1,p2),4), occurs_at(cross(p1,p1),5), occurs_at(cross(p1,p3),6) }
% @optimal { occurs_at(cross(p1,p3),0), occurs_at(cross(p3,p3),1), occurs_at(cross(p4,p5),2), occurs_at(cross(p1,p1),3), occurs_at(cross(p1,p3),4), occurs_at(cross(p1,p1),5), occurs_at(cross(p1,p2),6) }
%
% The eight optimal plans have seven crossings each. In all of them the two
% slowest cross together once, and the two fastest bring the torch back.

#include "../../../domains/bridge-crossing/variant-01.lp".

#const crossings = 9.

horizon(crossings).

person(p1; p2; p3; p4; p5).

crossing_time(p1,1; p2,6; p3,3; p4,8; p5,12).
