% Instance 01: The pairs of the same generation in the random graph of 1000
% edges.
% @expect sat
% @count 1
% @cautious { same_generation(n1,n11), same_generation(n51,n26), same_generation(n99,n98) }
%
% The one answer set shows 227500 atoms, too many to list here. The
% cautious claim names three of them.

#include "../../../domains/same-generation/variant-01.lp".
#include "../../../shared/graphs/random-dag-1k.lp".
