% Scenario 05: Larger 5-vertex instance, two cycles of different size.
% @expect sat
% @cost { 7 }
% @count optimal 2
% @optimal { start(a), traversed_by(a,b,1,s1), traversed_by(a,c,2,s2), traversed_by(b,a,1,s1), traversed_by(c,d,1,s2), traversed_by(d,e,1,s2), traversed_by(e,a,1,s2) }
% @optimal { start(a), traversed_by(a,b,1,s2), traversed_by(a,c,2,s1), traversed_by(b,a,1,s2), traversed_by(c,d,1,s1), traversed_by(d,e,1,s1), traversed_by(e,a,1,s1) }
%
% Two cycles share only the start: a -> b -> a (cost 2) and a -> c -> d -> e -> a
% (cost 5). A single salesman leaves the start once, so it can enter only one
% cycle; the two salesmen split them, for a total of 7, with two co-optimal
% assignments.

#include "../../../domains/traveling-salesman/variant-02.lp".

vertex(a; b; c; d; e).

% Small cycle: a-b-a.
edge(
    a,b,1;
    b,a,1
).

% Larger cycle: a-c-d-e-a.
edge(
    a,c,2;
    c,d,1;
    d,e,1;
    e,a,1
).

start(a).

salesman(s1; s2).
