% Scenario 05: Two chains that cannot end apart.
% @expect unsat
%
% Origin: constructed.
% Scale:  n, the number of inputs, not a multiple of 5. The expectation holds
%         at every such n.
% Known:  by argument.
% Rests on: instances/xor-chain/variant-01/01-two-orders-unsat.lp.
%
% The formula of scenario 01 of the xor chain, as clauses: both ends are the
% parity of all the inputs.

#include "../../../domains/satisfiability/variant-01.lp".
#include "../../../shared/formulas/xor-chains.lp".

#const n = 7.
