% Scenario 03: Four vertices with no red three and no blue four.
% @expect sat
% @count 40
%
% Origin: constructed.
% Scale:  n, the number of vertices. The count is that of n = 4.
% Known:  by argument and by the definition.
%
% Four vertices have six pairs, and 64 colorings. A blue four is all six pairs
% blue: one coloring. A red three is one of the four triangles with its three
% pairs red. Each triangle is red in 8 colorings; two triangles share one pair,
% and are red together in 2; any three of them cover all six pairs, as do all
% four, and are red together in 1. So 4 x 8 - 6 x 2 + 4 x 1 - 1 = 23 colorings
% have a red three, the one all blue not among them, and 64 - 23 - 1 = 40 have
% neither.

#include "../../../domains/ramsey-graphs/variant-02.lp".

#const n = 4.

vertex(1..n).
