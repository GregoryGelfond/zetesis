% Scenario 03: Three items of three sizes in two bins.
% @expect sat
% @count 4
% @answer-set { in(1,1), in(3,1), in(2,2) }
% @answer-set { in(1,2), in(2,2), in(3,1) }
%
% Origin: constructed.
% Scale:  fixed, at 3 items and 2 bins.
% Known:  by argument and by the definition.
%
% Items 1, 2 and 3, of sizes 2, 3 and 4, and two bins of 6. Items 2 and 3 make
% 7, so they go into different bins, and item 1 joins either: with item 3 it
% makes 6, with item 2 it makes 5. Those are two packings, and each is found
% once for each numbering of its two bins: four.

#include "../../../domains/bin-packing/variant-01.lp".

item(1..3).
size_of(1, 2; 2, 3; 3, 4).
capacity(6).
bins(2).
