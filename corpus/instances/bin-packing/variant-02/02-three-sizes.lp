% Scenario 02: Three items of three sizes, in the fewest bins.
% @expect sat
% @cost { 2 }
% @count optimal 12
%
% Origin: constructed.
% Scale:  fixed, at 3 items.
% Known:  by argument and by the definition.
% Rests on: instances/bin-packing/variant-01/03-three-sizes.lp.
%
% The items of scenario 03 of variant-01 and bins of 6, three of them to choose
% from, one for each item. The sizes sum to 9, more than one bin holds, and two
% bins hold them in the two packings of that scenario. Each packing puts its
% two parts into two of the three bins, in 3 x 2 ways: twelve answer sets use
% two bins.

#include "../../../domains/bin-packing/variant-02.lp".

item(1..3).
size_of(1, 2; 2, 3; 3, 4).
capacity(6).
