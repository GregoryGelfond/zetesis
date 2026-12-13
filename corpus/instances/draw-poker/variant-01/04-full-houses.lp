% Instance 04: The hands that are full houses: three cards of one rank and two of
% another.
% @expect sat
% @count 3744
%
% Each answer set is one hand, shown as five hand/3 atoms and its category;
% there are too many to list here.

#include "../../../domains/draw-poker/variant-01.lp".

player(hero).

required(hero,full_house).
