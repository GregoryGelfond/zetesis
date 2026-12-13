% Instance 01: The descendants of the root of the random graph of 1000 edges,
% with every thirteenth vertex blocked, and what lies beyond them.
% @expect sat
% @count 1
% @cautious { beyond(n207), reached(n500), reached(n906) }
%
% The one answer set shows 909 atoms, too many to list here. The
% cautious claim names atoms that the other shared graph would not give.

#include "../../../domains/stratified-reachability/variant-01.lp".
#include "../../../shared/graphs/random-dag-1k.lp".
#include "../../../shared/graphs/random-dag-1k-labels.lp".

#const modulus = 13.

start(n0).
