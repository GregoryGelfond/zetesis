% Scenario 01: The labellings of the triangle.
% @expect sat
% @count 12
% @answer-set { difference((1,2),1), difference((2,3),2), difference((3,1),3), value(1,0), value(2,1), value(3,3) }
% @answer-set { difference((1,2),1), difference((2,3),2), difference((3,1),3), value(1,3), value(2,2), value(3,0) }
% @answer-set { difference((1,2),1), difference((2,3),3), difference((3,1),2), value(1,1), value(2,0), value(3,3) }
% @answer-set { difference((1,2),1), difference((2,3),3), difference((3,1),2), value(1,2), value(2,3), value(3,0) }
% @answer-set { difference((1,2),2), difference((2,3),1), difference((3,1),3), value(1,0), value(2,2), value(3,3) }
% @answer-set { difference((1,2),2), difference((2,3),1), difference((3,1),3), value(1,3), value(2,1), value(3,0) }
% @answer-set { difference((1,2),2), difference((2,3),3), difference((3,1),1), value(1,1), value(2,3), value(3,0) }
% @answer-set { difference((1,2),2), difference((2,3),3), difference((3,1),1), value(1,2), value(2,0), value(3,3) }
% @answer-set { difference((1,2),3), difference((2,3),1), difference((3,1),2), value(1,0), value(2,3), value(3,2) }
% @answer-set { difference((1,2),3), difference((2,3),1), difference((3,1),2), value(1,3), value(2,0), value(3,1) }
% @answer-set { difference((1,2),3), difference((2,3),2), difference((3,1),1), value(1,0), value(2,3), value(3,1) }
% @answer-set { difference((1,2),3), difference((2,3),2), difference((3,1),1), value(1,3), value(2,0), value(3,2) }
%
% Origin: the case of the ASP Competition 2013 that clingo's tests hold.
% Scale:  fixed, at 3 vertices and 3 edges.
% Known:  by clingo, and by the count that clingo's test asserts.
%
% The three vertices take three of the numbers 0 to 3 with the differences 1,
% 2 and 3. The numbers are 0, 1, 3 or 0, 2, 3, each placed in 6 ways.

#include "../../../domains/graceful-graphs/variant-01.lp".
#include "../../../shared/graphs/cycle.lp".

#const n = 3.
