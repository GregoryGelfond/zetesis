% Scenario 01: A bin for each item.
% @expect sat
% @count 120
%
% Origin: constructed.
% Scale:  n, the number of items and of bins. The count is that of n = 5.
% Known:  by argument.
%
% Items of size 3 and bins of 5: no bin holds two. With as many bins as items
% every bin gets one, in n! ways.

#include "../../../domains/bin-packing/variant-01.lp".
#include "../../../shared/items/equal-sizes.lp".

#const n = 5.

capacity(5).
bins(n).
