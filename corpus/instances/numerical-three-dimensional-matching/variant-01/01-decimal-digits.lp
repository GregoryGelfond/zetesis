% Scenario 01: The one matching the decimal digits allow.
% @expect sat
% @count 1
%
% Origin: constructed.
% Scale:  n, the length of each list. The expectation holds at every n up to 9.
% Known:  by argument and by the definition.
%
% A triple i, 10j and 11k + 1 sums to 11n + 1 when i + 10j = 11 (n - k). With
% i and j below 10 that leaves i = j = n - k, so each number has one partner in
% each list.

#include "../../../domains/numerical-three-dimensional-matching/variant-01.lp".
#include "../../../shared/triples/decimal-digits.lp".

#const n = 5.

target(11*n+1).
