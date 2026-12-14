% Scenario 02: One bin too few.
% @expect unsat
%
% Origin: constructed, from the pigeonhole principle.
% Scale:  n, the number of items. The expectation holds at every n.
% Known:  by argument.
%
% No bin holds two of the items, so n items do not go into n - 1 bins.

#include "../../../domains/bin-packing/variant-01.lp".
#include "../../../shared/items/equal-sizes.lp".

#const n = 5.

capacity(5).
bins(n-1).
