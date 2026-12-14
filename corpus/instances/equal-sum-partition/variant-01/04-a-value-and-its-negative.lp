% Scenario 04: A value and its negative in opposite parts.
% @expect sat
% @count 2
% @answer-set { in(-1,a), in(2,a), in(1,b) }
% @answer-set { in(1,a), in(-1,b), in(2,b) }
%
% Origin: constructed.
% Known:  by argument and by the definition.
%
% The values sum to 2, so each part sums to 1: one part is 1 alone and the
% other is -1 and 2. With 1 in part a and -1 in part b, both add 1 to the
% difference of the parts. A sum that held each term by its number alone
% would count the two as one and find no split.

#include "../../../domains/equal-sum-partition/variant-01.lp".

value(-1; 1; 2).
