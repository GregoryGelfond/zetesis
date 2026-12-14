% Scenario 01: A bin for each item.
% @expect sat
% @count 1
%
% Origin: constructed.
% Scale:  n, the number of items and of bins. The expectation holds at every n.
% Known:  by argument.
% Rests on: instances/bin-packing/variant-01/01-an-item-a-bin.lp.
%
% The case of scenario 01 of variant-01: its n! answers are one packing.

#include "../../../domains/bin-packing/variant-03.lp".
#include "../../../shared/items/equal-sizes.lp".

#const n = 5.

capacity(5).
bins(n).
