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
%
% The cycle is cut by the two vertices marked odd, 1 and 3, into two arcs, and
% a choice is one arc or the other: a vertex that is not marked odd meets both
% of its edges or neither, and a vertex marked odd meets exactly one.

#include "../../../domains/tseitin/variant-01.lp".
#include "../../../shared/graphs/cycle.lp".

#const n = 5.

odd(1).
odd(3).
