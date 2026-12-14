% Scenario 01: All clauses but one.
% @expect sat
% @cost { -7 }
% @count optimal 8
%
% Origin: constructed.
% Scale:  n, the number of variables. The cost and the count are those of n = 3.
% Known:  by argument and by the definition.
%
% Each assignment makes exactly one of the 2 to the n clauses false, so every
% assignment satisfies all but one, and none does better.

#include "../../../domains/satisfiability/variant-02.lp".
#include "../../../shared/formulas/sign-patterns.lp".

#const n = 3.
