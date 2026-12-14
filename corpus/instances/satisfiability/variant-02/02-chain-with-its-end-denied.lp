% Scenario 02: A chain with its end denied, one clause given up.
% @expect sat
% @cost { -6 }
% @count optimal 7
%
% Origin: constructed.
% Scale:  n, the number of variables. The cost and the count are those of n = 6.
% Known:  by argument and by the definition.
% Rests on: instances/satisfiability/variant-01/02-chain-with-its-end-denied-unsat.lp.
%
% The n + 1 clauses cannot all hold (scenario 02 of variant-01), and giving up
% any one of them frees the rest: n are satisfied, in n + 1 ways. Each way is
% one assignment: the clauses before the one given up make every variable up to
% it true, and those after it, back from the denied end, make every later
% variable false.

#include "../../../domains/satisfiability/variant-02.lp".
#include "../../../shared/formulas/implication-chain.lp".

#const n = 6.

clause(n, -n).
