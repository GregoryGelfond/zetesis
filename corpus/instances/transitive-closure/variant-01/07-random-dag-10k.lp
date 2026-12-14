% Scenario 07: Every path of the random graph of 10000 edges.
% @expect sat
% @count 1
% @cautious { reachable_from(n1000,n0), reachable_from(n5289,n72), reachable_from(n999,n68) }
%
% The one answer set shows 75744 atoms, too many to list here. The
% cautious claim names atoms that the other shared graph would not give.

#include "../../../domains/transitive-closure/variant-01.lp".
#include "../../../shared/graphs/random-dag-10k.lp".
