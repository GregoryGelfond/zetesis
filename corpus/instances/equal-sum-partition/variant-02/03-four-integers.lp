% Scenario 03: The integers from 1 to 4 split in two.
% @expect sat
% @count 1
% @answer-set { in(1,a), in(4,a), in(2,b), in(3,b) }
%
% Origin: constructed.
% Scale:  fixed, at 4 values.
% Known:  by argument and by the definition.
% Rests on: instances/equal-sum-partition/variant-01/03-four-integers.lp.
%
% The one split of scenario 03 of variant-01, found once: the least value, 1,
% is in part a.

#include "../../../domains/equal-sum-partition/variant-02.lp".

value(1..4).
