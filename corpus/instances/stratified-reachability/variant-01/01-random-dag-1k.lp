% Instance 01: The descendants of the root of the random graph of 1000 edges,
% with every thirteenth vertex blocked, and what lies beyond them.
% @expect sat
% @count 1
%
% The one answer set shows 909 atoms, too many to list here.

#include "../../../domains/stratified-reachability/variant-01.lp".
#include "../../../shared/graphs/random-dag-1k.lp".
#include "../../../shared/graphs/random-dag-1k-labels.lp".

#const modulus = 13.

start(n0).
