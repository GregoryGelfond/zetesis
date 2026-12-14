% Scenario 02: A chain of implications, all of it the opponent's.
% @expect unsat
%
% Origin: constructed.
% Scale:  n, the number of variables. The expectation holds at every n.
% Known:  by argument.
%
% The opponent makes every variable true and wins; the chooser has nothing to
% say.

#include "../../../domains/two-qbf/variant-01.lp".
#include "../../../shared/formulas/implication-chain.lp".

#const n = 6.
