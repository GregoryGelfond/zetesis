% Scenario 03: Two chains that cannot end apart, all but one clause.
% @expect sat
% @cost { -49 }
%
% Origin: constructed.
% Scale:  n, the number of inputs, not a multiple of 5. The cost is that of
%         n = 7: all but one of the 8 (n - 1) + 2 clauses.
% Known:  by argument.
% Rests on: instances/xor-chain/variant-01/01-two-orders-unsat.lp.
%
% No assignment satisfies all 50 clauses: the formula is that of scenario 01
% of the xor chain, which has no model. With every input false both chains
% end even, and every clause holds but the one that asks for an odd end.

#include "../../../domains/satisfiability/variant-02.lp".
#include "../../../shared/formulas/xor-chains.lp".

#const n = 7.
