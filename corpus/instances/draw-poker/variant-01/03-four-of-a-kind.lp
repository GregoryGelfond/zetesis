% Instance 03: The hands with four cards of one rank: thirteen ranks, each with one of
% the 48 other cards.
% @expect sat
% @count 624
%
% Each answer set is one hand, shown as five hand/3 atoms and its category;
% there are too many to list here.

#include "../../../domains/draw-poker/variant-01.lp".

player(hero).

required(hero,four_of_a_kind).
