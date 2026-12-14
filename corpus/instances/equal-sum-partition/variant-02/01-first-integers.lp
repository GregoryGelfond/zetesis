% Scenario 01: The integers from 1 to n split in two.
% @expect sat
% @count 4
%
% Origin: constructed.
% Scale:  n, the number of values. The expectation holds when n or n + 1 is a
%         multiple of 4; the count is that of n = 7.
% Known:  by argument.
% Rests on: instances/equal-sum-partition/variant-01/01-first-integers.lp.
%
% The case of scenario 01 of variant-01: its eight answers are four splits.

#include "../../../domains/equal-sum-partition/variant-02.lp".
#include "../../../shared/numbers/first-integers.lp".

#const n = 7.
