% Scenario 03: Every two make a good, and one company is controlled.
% @expect sat
% @cost { 4 }
% @count optimal 4
%
% Origin: constructed.
% Scale:  n, the number of companies, three or more. The cost and the count
%         are both n - 1, here those of n = 5.
% Known:  by argument and by the definition.
% Rests on: instances/strategic-companies/variant-01/04-all-pairs-one-controlled.lp.
%
% The case of scenario 04 of variant-01: every one of its sets has n - 1
% companies.

#include "../../../domains/strategic-companies/variant-02.lp".
#include "../../../shared/holdings/all-pairs.lp".

#const n = 5.

controls(2, 1).
controls(3, 1).
