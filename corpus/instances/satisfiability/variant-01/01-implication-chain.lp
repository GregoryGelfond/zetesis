% Scenario 01: A chain of implications.
% @expect sat
% @count 1
%
% Origin: constructed.
% Scale:  n, the number of variables. The expectation holds at every n.
% Known:  by argument and by the definition.
%
% The first variable holds and each hands its truth to the next: all are true,
% and there is no other way.

#include "../../../domains/satisfiability/variant-01.lp".
#include "../../../shared/formulas/implication-chain.lp".

#const n = 6.
