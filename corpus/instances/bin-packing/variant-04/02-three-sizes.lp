% Scenario 02: Three items of three sizes, in the fewest bins, each packing once.
% @expect sat
% @cost { 2 }
% @count optimal 2
%
% Origin: constructed.
% Scale:  fixed, at 3 items.
% Known:  by argument and by the definition.
% Rests on: instances/bin-packing/variant-02/02-three-sizes.lp.
%
% The packings into two bins of scenario 02 of variant-02, each found once. By
% the axiom a bin after the first holds an item only if the bin before it holds
% a lesser one, so a packing into two bins uses bins 1 and 2, with item 1 in
% bin 1: one numbering for each of the two packings. And whatever is in bin 2
% has item 1, a lesser item, in bin 1, so both packings are kept, and two bins
% are still the fewest.

#include "../../../domains/bin-packing/variant-04.lp".

item(1..3).
size_of(1, 2; 2, 3; 3, 4).
capacity(6).
