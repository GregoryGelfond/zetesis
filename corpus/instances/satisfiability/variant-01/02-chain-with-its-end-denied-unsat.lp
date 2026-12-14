% Scenario 02: A chain of implications with its end denied.
% @expect unsat
%
% Origin: constructed.
% Scale:  n, the number of variables. The expectation holds at every n.
% Known:  by argument and by the definition.
%
% The chain makes the last variable true, and one more clause says it is
% false.

#include "../../../domains/satisfiability/variant-01.lp".
#include "../../../shared/formulas/implication-chain.lp".

#const n = 6.

clause(n, -n).
