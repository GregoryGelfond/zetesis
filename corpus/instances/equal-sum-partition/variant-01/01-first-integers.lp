% Scenario 01: The integers from 1 to n split in two.
% @expect sat
% @count 8
%
% Origin: constructed.
% Scale:  n, the number of values. The expectation holds when n or n + 1 is a
%         multiple of 4; the count is that of n = 7.
% Known:  by argument.
%
% The integers from 1 to n sum to n (n + 1) / 2, which must be even to be
% halved. When it is they can be split: of four numbers in a row the two ends
% weigh what the two in the middle do, and when three are left over they are
% the first three, with 1 + 2 = 3. For 7 each part sums to 14, and the part
% that holds 7 adds to it smaller numbers that sum to 7: 6 + 1, 5 + 2, 4 + 3 or
% 4 + 2 + 1, and no others, since 3 + 2 + 1 is 6. Those are four splits, each
% found twice, since the two parts have names.

#include "../../../domains/equal-sum-partition/variant-01.lp".
#include "../../../shared/numbers/first-integers.lp".

#const n = 7.
