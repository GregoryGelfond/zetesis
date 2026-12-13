% Instance 02: The hands that are royal flushes: the ten to the ace of one suit.
% @expect sat
% @count 4
% @answer-set { category(hero,royal_flush), hand(hero,10,clubs), hand(hero,11,clubs), hand(hero,12,clubs), hand(hero,13,clubs), hand(hero,14,clubs) }
% @answer-set { category(hero,royal_flush), hand(hero,10,diamonds), hand(hero,11,diamonds), hand(hero,12,diamonds), hand(hero,13,diamonds), hand(hero,14,diamonds) }
% @answer-set { category(hero,royal_flush), hand(hero,10,hearts), hand(hero,11,hearts), hand(hero,12,hearts), hand(hero,13,hearts), hand(hero,14,hearts) }
% @answer-set { category(hero,royal_flush), hand(hero,10,spades), hand(hero,11,spades), hand(hero,12,spades), hand(hero,13,spades), hand(hero,14,spades) }

#include "../../../domains/draw-poker/variant-01.lp".

player(hero).

required(hero,royal_flush).
