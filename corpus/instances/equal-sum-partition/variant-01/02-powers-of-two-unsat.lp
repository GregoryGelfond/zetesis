% Scenario 02: No split of the powers of two.
% @expect unsat
%
% Origin: constructed.
% Scale:  n, the number of values. The expectation holds at every n.
% Known:  by argument.
%
% The greatest power of two is more than all the smaller ones together, so the
% part that holds it is the heavier.

#include "../../../domains/equal-sum-partition/variant-01.lp".
#include "../../../shared/numbers/powers-of-two.lp".

#const n = 6.
