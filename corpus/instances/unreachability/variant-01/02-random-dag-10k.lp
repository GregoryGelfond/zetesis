% Instance 02: The vertices of the random graph of 10000 edges that the
% deepest leaf does not reach.
% @expect sat
% @count 1
% @cautious { unreachable(n1000), unreachable(n5093), unreachable(n999) }
%
% The one answer set shows 9070 atoms, too many to list here. The
% cautious claim names atoms that the other shared graph would not give.

#include "../../../domains/unreachability/variant-01.lp".
#include "../../../shared/graphs/random-dag-10k.lp".

start(n8527).
