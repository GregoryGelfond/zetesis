% Scenario 01: Two items to a bin.
% @expect sat
% @cost { 3 }
% @count optimal 15
%
% Origin: constructed.
% Scale:  n, the number of items. The cost and the count are those of n = 5.
% Known:  by argument.
% Rests on: instances/bin-packing/variant-02/01-two-items-a-bin.lp.
%
% The case of scenario 01 of variant-02, now with a count: five items make two
% pairs and one alone in 15 ways, 5 choices of the item alone and 3 ways to
% pair the other four.

#include "../../../domains/bin-packing/variant-04.lp".
#include "../../../shared/items/equal-sizes.lp".

#const n = 5.

capacity(7).
