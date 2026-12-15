% Scenario 03: The same 21 inputs in two orders.
% @expect unsat
%
% Origin: constructed.
% Scale:  n, the number of inputs, not a multiple of 5. The expectation holds
%         at every such n.
% Known:  by argument.
% Rests on: instances/xor-chain/variant-01/01-two-orders-unsat.lp.
%
% The case of scenario 01 of variant-01. Here the order does not reach the
% search: both chains count the same inputs.
%
% The case of scenario 01 at n = 21, a size fixed for the batch `panel`.

#include "../../../domains/xor-chain/variant-02.lp".
#include "../../../shared/chains/two-orders.lp".

#const n = 21.
