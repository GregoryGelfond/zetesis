% Scenario 06: Every path of the random graph of 1000 edges.
% @expect sat
% @count 1
% @cautious { reachable_from(n1,n0), reachable_from(n532,n4), reachable_from(n99,n65) }
%
% The one answer set shows 5539 atoms, too many to list here. The
% cautious claim names three of them.

#include "../../../domains/transitive-closure/variant-01.lp".
#include "../../../shared/graphs/random-dag-1k.lp".
