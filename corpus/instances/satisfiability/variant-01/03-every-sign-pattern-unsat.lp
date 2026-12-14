% Scenario 03: Every clause over the variables.
% @expect unsat
%
% Origin: constructed.
% Scale:  n, the number of variables. The expectation holds at every n of 1
%         or more; with no variable the input states no clause.
% Known:  by argument and by the definition.
%
% Each assignment makes one of the clauses false: the one whose every literal
% it denies.

#include "../../../domains/satisfiability/variant-01.lp".
#include "../../../shared/formulas/sign-patterns.lp".

#const n = 3.
