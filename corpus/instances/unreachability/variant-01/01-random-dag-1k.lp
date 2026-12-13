% Instance 01: The vertices of the random graph of 1000 edges that the deepest
% leaf does not reach.
% @expect sat
% @count 1
%
% The one answer set shows 896 atoms, too many to list here.

#include "../../../domains/unreachability/variant-01.lp".
#include "../../../shared/graphs/random-dag-1k.lp".

start(n742).
