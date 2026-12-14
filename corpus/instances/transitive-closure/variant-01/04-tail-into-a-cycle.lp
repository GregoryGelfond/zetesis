% Scenario 04: A tail that leads into a cycle.
% @expect sat
% @count 1
% @answer-set { reachable_from(a,b), reachable_from(a,c), reachable_from(b,b),
%               reachable_from(b,c), reachable_from(c,b), reachable_from(c,c) }
%
% Origin: constructed.
% Scale:  fixed, at 3 vertices and 3 edges.
% Known:  by argument and by the definition.
%
% An edge leads from a to b, and b and c lead to each other. A path goes from
% a to b and on to c. From b a path goes to c and back, and from c to b and
% back, so each of the two is reachable from itself. No edge leads to a, so a
% is reachable from no vertex, itself included. The program chooses nothing
% and negates nothing, so this is its one answer set.

#include "../../../domains/transitive-closure/variant-01.lp".

edge(a, b, 1; b, c, 1; c, b, 1).
