% Instance 02: The descendants of the root of the random graph of 10000 edges,
% with every thirteenth vertex blocked, and what lies beyond them.
% @expect sat
% @count 1
%
% The one answer set shows 9091 atoms, too many to list here.

#include "../../../domains/stratified-reachability/variant-01.lp".
#include "../../../shared/graphs/random-dag-10k.lp".
#include "../../../shared/graphs/random-dag-10k-labels.lp".

#const modulus = 13.

start(n0).
