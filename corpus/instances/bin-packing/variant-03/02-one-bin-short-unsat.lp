% Scenario 02: One bin too few.
% @expect unsat
%
% Origin: constructed, from the pigeonhole principle.
% Scale:  n, the number of items. The expectation holds at every n.
% Known:  by argument.
% Rests on: instances/bin-packing/variant-01/02-one-bin-short-unsat.lp.
%
% The case of scenario 02 of variant-01. With the bins in order the first
% n - 1 items take the n - 1 bins in turn, and the last has none.

#include "../../../domains/bin-packing/variant-03.lp".
#include "../../../shared/items/equal-sizes.lp".

#const n = 5.

capacity(5).
bins(n-1).
