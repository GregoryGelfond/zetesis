% Instance 01: The number of ancestors of every vertex of the random graph of
% 1000 edges.
% @expect sat
% @count 1
% @cautious { ancestor_count(n0,0), ancestor_count(n507,8), ancestor_count(n99,4) }
%
% The one answer set shows 909 atoms, too many to list here. The
% cautious claim names three of them.

#include "../../../domains/ancestor-count/variant-01.lp".
#include "../../../shared/graphs/random-dag-1k.lp".
