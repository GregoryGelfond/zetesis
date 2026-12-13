% Instance 01: The vertices reached from the deepest leaf of the random graph
% of 1000 edges: its ancestors.
% @expect sat
% @count 1
% @answer-set { reachable(n0), reachable(n2), reachable(n7), reachable(n10), reachable(n34), reachable(n36), reachable(n48), reachable(n131), reachable(n226), reachable(n440), reachable(n683), reachable(n688), reachable(n742) }

#include "../../../domains/reachability/variant-01.lp".
#include "../../../shared/graphs/random-dag-1k.lp".

start(n742).
