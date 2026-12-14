% Scenario 03: Four vertices without a triangle of one color.
% @expect sat
% @count 18
%
% Origin: constructed.
% Scale:  n, the number of vertices. The count is that of n = 4.
% Known:  by argument and by the definition.
%
% No three vertices are joined in red, and none in blue: none have their three
% pairs red, and none have their three pairs not red. A vertex with three red
% pairs would leave the three other ends with no red pair among them, and one
% with no red pair would leave them with all three red, so every vertex has
% one red pair or two. Then the red pairs make paths and rings that leave no
% vertex out: two pairs with no end in common, in 3 ways, one for each partner
% of vertex 1; a path through the four vertices, in 4! / 2 = 12; or a ring of
% them, in 3! / 2 = 3. In each of these, leaving out any one vertex leaves one
% or two red pairs among the other three, never none and never three:
% 3 + 12 + 3 = 18 colorings.

#include "../../../domains/ramsey-graphs/variant-01.lp".

#const n = 4.

vertex(1..n).
