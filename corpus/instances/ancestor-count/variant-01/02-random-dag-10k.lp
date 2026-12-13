% Instance 02: The number of ancestors of every vertex of the random graph of
% 10000 edges.
% @expect sat
% @count 1
% @cautious { ancestor_count(n1000,4), ancestor_count(n5091,7), ancestor_count(n999,8) }
%
% The one answer set shows 9091 atoms, too many to list here. The
% cautious claim names atoms that the other shared graph would not give.

#include "../../../domains/ancestor-count/variant-01.lp".
#include "../../../shared/graphs/random-dag-10k.lp".
