% Scenario 03: Three items of three sizes in two bins.
% @expect sat
% @count 2
% @answer-set { in(1,1), in(3,1), in(2,2) }
% @answer-set { in(1,1), in(2,1), in(3,2) }
%
% Origin: constructed.
% Scale:  fixed, at 3 items and 2 bins.
% Known:  by argument and by the definition.
% Rests on: instances/bin-packing/variant-01/03-three-sizes.lp.
%
% The two packings of scenario 03 of variant-01, each found once. No item is
% less than item 1, so the axiom keeps it out of bin 2: it is in bin 1, which
% fixes the numbering of the two bins; and whatever is in bin 2 has item 1, a
% lesser item, in bin 1, so both packings are kept.

#include "../../../domains/bin-packing/variant-03.lp".

item(1..3).
size_of(1, 2; 2, 3; 3, 4).
capacity(6).
bins(2).
