% Scenario 05: Three depots, one customer each, asymmetric edge times and windows.
% @expect sat
% @cost { 6 }
% @note  clingcon leaves the CSP visit-times free, so there the optimal class is intractable to enumerate; under clingo it is the one display below
% @optimal { depot(s1,a), depot(s2,b), depot(s3,c), tour_time(s1,3), tour_time(s2,4), tour_time(s3,5), traversed_by(a,p,1,s1), traversed_by(b,q,1,s2), traversed_by(c,r,1,s3), traversed_by(p,a,1,s1), traversed_by(q,b,1,s2), traversed_by(r,c,1,s3), visit_time(a,s1,3), visit_time(b,s2,4), visit_time(c,s3,5), visit_time(p,s1,2), visit_time(q,s2,1), visit_time(r,s3,3) }
%
% Three disjoint 2-cycles, one per depot-customer pair, with asymmetric out- and
% back-times so a customer's visit time depends on the traversal direction. Each
% window admits the natural tour:
%   s1: a, p. a -> p time 2, p -> a time 1. visit p at 2 in [0,3]; tour_time 3.
%   s2: b, q. b -> q time 1, q -> b time 3. visit q at 1 in [0,2]; tour_time 4.
%   s3: c, r. c -> r time 3, r -> c time 2. visit r at 3 in [0,4]; tour_time 5.
% No cross-cluster edges, so each salesman patrols its own pair. Total cost 6 (six
% unit edges).

#include "../../../domains/traveling-salesman/variant-04.lp".

vertex(a; b; c; p; q; r).

edge(
    a,p,1;
    p,a,1;
    b,q,1;
    q,b,1;
    c,r,1;
    r,c,1
).

edge_time(
    a,p,2;
    p,a,1;
    b,q,1;
    q,b,3;
    c,r,3;
    r,c,2
).

salesman(s1; s2; s3).
depot(
    s1,a;
    s2,b;
    s3,c
).

time_window(
    p,0,3;
    q,0,2;
    r,0,4
).
