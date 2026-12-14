% Scenario 01: The same inputs in two orders.
% @expect unsat
%
% Origin: constructed.
% Scale:  n, the number of inputs, not a multiple of 5. The expectation holds
%         at every such n.
% Known:  by argument.
%
% Both chains read every input once, so each ends odd exactly when an odd
% number of the inputs are on, in whatever order it reads them. They never
% end apart.

#include "../../../domains/xor-chain/variant-01.lp".
#include "../../../shared/chains/two-orders.lp".

#const n = 7.
