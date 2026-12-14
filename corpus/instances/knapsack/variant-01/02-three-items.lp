% Scenario 02: Three items, and the lightest left out.
% @expect sat
% @cost { -220 }
% @count optimal 1
%
% Origin: written.
% Scale:  fixed, at 3 items.
% Known:  by the definition.
%
% Three items weigh 10, 20 and 30 and are worth 60, 100 and 120; the knapsack
% holds 50. The first is worth the most for its weight, and the best packing
% leaves it out: the other two fill the knapsack and are worth 220.

#include "../../../domains/knapsack/variant-01.lp".

item(a; b; c).

weight_of(a, 10; b, 20; c, 30).
value_of(a, 60; b, 100; c, 120).

capacity(50).
