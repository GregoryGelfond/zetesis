% Scenario 04: Two odd vertices on a cycle.
% @expect sat
% @count 2
% @answer-set { chosen((1,2)), chosen((2,3)) }
% @answer-set { chosen((3,4)), chosen((4,5)), chosen((5,1)) }
%
% Origin: constructed.
% Scale:  n, the number of vertices. The count holds at every n of three or
%         more; the answer sets are those of n = 5.
% Known:  by argument and by the definition.
% Rests on: instances/tseitin/variant-01/04-cycle-two-odd.lp.
%
% The case of scenario 04 of variant-01.

#include "../../../domains/tseitin/variant-02.lp".
#include "../../../shared/graphs/cycle.lp".

#const n = 5.

odd(1).
odd(3).
