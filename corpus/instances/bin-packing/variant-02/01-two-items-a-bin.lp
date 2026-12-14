% Scenario 01: Two items to a bin.
% @expect sat
% @cost { 3 }
%
% Origin: constructed.
% Scale:  n, the number of items. The cost is that of n = 5.
% Known:  by argument.
%
% Items of size 3 and bins of 7: a bin holds two and not three, so n / 2 bins
% are needed, rounded up.

#include "../../../domains/bin-packing/variant-02.lp".
#include "../../../shared/items/equal-sizes.lp".

#const n = 5.

capacity(7).
