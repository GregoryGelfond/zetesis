% Scenario 01: A sum of powers of two.
% @expect sat
% @count 1
%
% Origin: constructed.
% Scale:  n, the number of values. The expectation holds for n from 1 to
%         30, where 2 to the n is a 32-bit integer.
% Known:  by argument and by the definition.
%
% The powers of two below 2 to the n sum to each number below it in exactly
% one way, the one its binary digits spell. The target leaves out the value 1.

#include "../../../domains/subset-sum/variant-01.lp".
#include "../../../shared/numbers/powers-of-two.lp".

#const n = 6.

target(2**n-2).
