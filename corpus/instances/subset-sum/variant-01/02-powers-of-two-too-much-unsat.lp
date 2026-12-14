% Scenario 02: No sum of powers of two as great as the next power.
% @expect unsat
%
% Origin: constructed.
% Scale:  n, the number of values. The expectation holds at every n.
% Known:  by argument and by the definition.
%
% All the values together sum to 2 to the n less one.

#include "../../../domains/subset-sum/variant-01.lp".
#include "../../../shared/numbers/powers-of-two.lp".

#const n = 6.

target(2**n).
