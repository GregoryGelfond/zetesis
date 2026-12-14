% Scenario 03: Two chains that cannot end apart, all of it the opponent's.
% @expect sat
% @count 1
%
% Origin: constructed.
% Scale:  n, the number of inputs, not a multiple of 5. The expectation holds
%         at every such n.
% Known:  by argument.
% Rests on: instances/xor-chain/variant-01/01-two-orders-unsat.lp.
%
% The formula has no model (scenario 01 of the xor chain), so the opponent
% cannot win, and the chooser, who has no variable, has the one answer set,
% which shows nothing. To see that it is one, every assignment of the
% opponent's has to be ruled out: the whole of the work is in that.

#include "../../../domains/two-qbf/variant-01.lp".
#include "../../../shared/formulas/xor-chains.lp".

#const n = 7.
