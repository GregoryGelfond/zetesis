% Scenario 02: No three odd numbers sum to an even one.
% @expect unsat
%
% Origin: constructed.
% Scale:  n, the length of each list. The expectation holds at every n.
% Known:  by argument and by the definition.
%
% Three odd numbers sum to an odd number, and the target is even.

#include "../../../domains/numerical-three-dimensional-matching/variant-01.lp".
#include "../../../shared/triples/odd-numbers.lp".

#const n = 5.

target(2*n).
