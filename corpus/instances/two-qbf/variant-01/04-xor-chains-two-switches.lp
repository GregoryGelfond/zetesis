% Scenario 04: Two chains, and two switches on the last two clauses.
% @expect sat
% @count 1
% @answer-set { chosen(20,true), chosen(21,true) }
%
% Origin: constructed.
% Scale:  n, the number of inputs, not a multiple of 5. The expectation holds
%         at every such n; the answer set is that of n = 7, whose switches
%         are the variables 20 and 21.
% Known:  by argument.
% Rests on: instances/xor-chain/variant-01/01-two-orders-unsat.lp.
%
% The chooser has two variables, and each of the two last clauses is let go
% when its switch is false. With both switches true the formula is whole, and
% the opponent cannot win, since the whole formula has no model (scenario 01
% of the xor chain). With one or both false, a last clause is gone, and the
% opponent wins: with every input false both chains end even, and with one
% input true both end odd.

#include "../../../domains/two-qbf/variant-01.lp".
#include "../../../shared/formulas/xor-chains.lp".

#const n = 7.

clause(apart(1), -(3*n-1)).
clause(apart(2), -(3*n)).

chooser(3*n-1).
chooser(3*n).
