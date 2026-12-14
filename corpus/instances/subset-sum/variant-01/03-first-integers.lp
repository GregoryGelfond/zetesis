% Scenario 03: The ways to write n as a sum of different numbers.
% @expect sat
% @count 5
%
% Origin: constructed.
% Scale:  n, the number of values. The count is that of n = 7.
% Known:  by argument and by the definition.
%
% The integers from 1 to n sum to n in as many ways as n has partitions into
% different parts. For 7 there are five: 7, 6 + 1, 5 + 2, 4 + 3 and 4 + 2 + 1,
% and no others, since with 3 the greatest part the most is 3 + 2 + 1 = 6.

#include "../../../domains/subset-sum/variant-01.lp".
#include "../../../shared/numbers/first-integers.lp".

#const n = 7.

target(n).
