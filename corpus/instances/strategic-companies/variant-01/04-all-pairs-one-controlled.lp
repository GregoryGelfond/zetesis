% Scenario 04: Every two make a good, and one company is controlled.
% @expect sat
% @count 4
%
% Origin: constructed.
% Scale:  n, the number of companies, three or more. The count is n - 1,
%         here that of n = 5.
% Known:  by argument.
%
% A set that leaves out two companies does not make their good, so a set
% holds all companies or all but one. Company 1 is controlled by 2 and 3:
% the set that leaves out company 1 holds 2 and 3 and so cannot stand. The
% sets that leave out one other company remain, and they are within the set
% of all.

#include "../../../domains/strategic-companies/variant-01.lp".
#include "../../../shared/holdings/all-pairs.lp".

#const n = 5.

controls(2, 1).
controls(3, 1).
