% Scenario 01: Items worth their weight.
% @expect sat
% @cost { -7 }
% @count optimal 5
%
% Origin: constructed.
% Scale:  n, the number of items, and the capacity. The cost and the count are
%         those of n = 7.
% Known:  by argument and by the definition.
% Rests on: instances/subset-sum/variant-01/03-first-integers.lp.
%
% Each item is worth what it weighs, so a packing is worth its weight and the
% best fills the knapsack exactly: any items whose weights sum to n. Those are
% the five sums of scenario 03 of the subset sum.

#include "../../../domains/knapsack/variant-01.lp".
#include "../../../shared/items/worth-their-weight.lp".

#const n = 7.

capacity(n).
