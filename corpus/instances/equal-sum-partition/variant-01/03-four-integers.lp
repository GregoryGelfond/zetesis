% Scenario 03: The integers from 1 to 4 split in two.
% @expect sat
% @count 2
% @answer-set { in(1,a), in(4,a), in(2,b), in(3,b) }
% @answer-set { in(2,a), in(3,a), in(1,b), in(4,b) }
%
% Origin: constructed.
% Scale:  fixed, at 4 values.
% Known:  by argument and by the definition.
%
% The integers from 1 to 4 sum to 10, so each part sums to 5. The part that
% holds 4 adds 1 to it and nothing else: 2 or 3 would make too much. So there
% is one split, 1 and 4 against 2 and 3, found twice, since the two parts have
% names.

#include "../../../domains/equal-sum-partition/variant-01.lp".

value(1..4).
