% Scenario 04: No sum of even values is odd.
% @expect unsat
%
% Origin: constructed.
% Scale:  n, the number of values. The expectation holds at every n.
% Known:  by argument and by the definition.
%
% A sum of even values is even, and the target is odd.

#include "../../../domains/subset-sum/variant-01.lp".
#include "../../../shared/numbers/even-integers.lp".

#const n = 6.

target(2*n+1).
