% Scenario 06: Layered DAG with a resource-cost cap that binds.
% @expect sat
% @cost { 7 4 }
% @count optimal 2
% @cautious optimal { included(b2,c1,2,3), included(c1,t,1,5) }
% @optimal { end(t), included(a1,b2,3,2), included(b2,c1,2,3), included(c1,t,1,5), included(s,a1,1,5), start(s) }
% @optimal { end(t), included(a3,b2,2,3), included(b2,c1,2,3), included(c1,t,1,5), included(s,a3,2,3), start(s) }
%
% The 11-vertex, 24-edge layered DAG from variant-01, lifted to /4 edges.
% Resource costs run inversely to weight, so the cheapest-by-weight path carries
% the largest cost:
%   s -> a1 -> b1 -> c1 -> t   weight 4, cost 20
% maximum_cost(15) rules that path out, forcing a heavier-weight route whose
% cost stays in budget. The two optima share the b2 -> c1 -> t tail.

#include "../../../domains/shortest-path/variant-03.lp".

vertex(s; a1; a2; a3; b1; b2; b3; c1; c2; c3; t).

edge(
    s,a1,1,5;
    s,a2,4,1;
    s,a3,2,3;
    a1,b1,1,5;
    a1,b2,3,2;
    a1,b3,5,1;
    a2,b1,2,3;
    a2,b2,1,5;
    a2,b3,3,2;
    a3,b1,4,1;
    a3,b2,2,3;
    a3,b3,1,5;
    b1,c1,1,5;
    b1,c2,3,2;
    b1,c3,5,1;
    b2,c1,2,3;
    b2,c2,1,5;
    b2,c3,3,2;
    b3,c1,4,1;
    b3,c2,2,3;
    b3,c3,1,5;
    c1,t,1,5;
    c2,t,3,2;
    c3,t,2,3
).

start(s).
end(t).

maximum_cost(15).
