% Instance 02: The vertices of the random graph of 10000 edges that the
% deepest leaf does not reach.
% @expect sat
% @count 1
%
% The one answer set shows 9070 atoms, too many to list here.

#include "../../../domains/unreachability/variant-01.lp".
#include "../../../shared/graphs/random-dag-10k.lp".

start(n8527).
