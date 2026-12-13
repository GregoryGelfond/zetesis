% Instance 05: Two players who both hold a royal flush. There is one deck, so
% their suits differ: four suits for the first and three for the second.
% @expect sat
% @count 12
% @answer-set { category(hero,royal_flush), category(villain,royal_flush), hand(hero,10,clubs), hand(hero,11,clubs), hand(hero,12,clubs), hand(hero,13,clubs), hand(hero,14,clubs), hand(villain,10,diamonds), hand(villain,11,diamonds), hand(villain,12,diamonds), hand(villain,13,diamonds), hand(villain,14,diamonds) }
% @answer-set { category(hero,royal_flush), category(villain,royal_flush), hand(hero,10,clubs), hand(hero,11,clubs), hand(hero,12,clubs), hand(hero,13,clubs), hand(hero,14,clubs), hand(villain,10,hearts), hand(villain,11,hearts), hand(villain,12,hearts), hand(villain,13,hearts), hand(villain,14,hearts) }
% @answer-set { category(hero,royal_flush), category(villain,royal_flush), hand(hero,10,clubs), hand(hero,11,clubs), hand(hero,12,clubs), hand(hero,13,clubs), hand(hero,14,clubs), hand(villain,10,spades), hand(villain,11,spades), hand(villain,12,spades), hand(villain,13,spades), hand(villain,14,spades) }
% @answer-set { category(hero,royal_flush), category(villain,royal_flush), hand(hero,10,diamonds), hand(hero,11,diamonds), hand(hero,12,diamonds), hand(hero,13,diamonds), hand(hero,14,diamonds), hand(villain,10,clubs), hand(villain,11,clubs), hand(villain,12,clubs), hand(villain,13,clubs), hand(villain,14,clubs) }
% @answer-set { category(hero,royal_flush), category(villain,royal_flush), hand(hero,10,diamonds), hand(hero,11,diamonds), hand(hero,12,diamonds), hand(hero,13,diamonds), hand(hero,14,diamonds), hand(villain,10,hearts), hand(villain,11,hearts), hand(villain,12,hearts), hand(villain,13,hearts), hand(villain,14,hearts) }
% @answer-set { category(hero,royal_flush), category(villain,royal_flush), hand(hero,10,diamonds), hand(hero,11,diamonds), hand(hero,12,diamonds), hand(hero,13,diamonds), hand(hero,14,diamonds), hand(villain,10,spades), hand(villain,11,spades), hand(villain,12,spades), hand(villain,13,spades), hand(villain,14,spades) }
% @answer-set { category(hero,royal_flush), category(villain,royal_flush), hand(hero,10,hearts), hand(hero,11,hearts), hand(hero,12,hearts), hand(hero,13,hearts), hand(hero,14,hearts), hand(villain,10,clubs), hand(villain,11,clubs), hand(villain,12,clubs), hand(villain,13,clubs), hand(villain,14,clubs) }
% @answer-set { category(hero,royal_flush), category(villain,royal_flush), hand(hero,10,hearts), hand(hero,11,hearts), hand(hero,12,hearts), hand(hero,13,hearts), hand(hero,14,hearts), hand(villain,10,diamonds), hand(villain,11,diamonds), hand(villain,12,diamonds), hand(villain,13,diamonds), hand(villain,14,diamonds) }
% @answer-set { category(hero,royal_flush), category(villain,royal_flush), hand(hero,10,hearts), hand(hero,11,hearts), hand(hero,12,hearts), hand(hero,13,hearts), hand(hero,14,hearts), hand(villain,10,spades), hand(villain,11,spades), hand(villain,12,spades), hand(villain,13,spades), hand(villain,14,spades) }
% @answer-set { category(hero,royal_flush), category(villain,royal_flush), hand(hero,10,spades), hand(hero,11,spades), hand(hero,12,spades), hand(hero,13,spades), hand(hero,14,spades), hand(villain,10,clubs), hand(villain,11,clubs), hand(villain,12,clubs), hand(villain,13,clubs), hand(villain,14,clubs) }
% @answer-set { category(hero,royal_flush), category(villain,royal_flush), hand(hero,10,spades), hand(hero,11,spades), hand(hero,12,spades), hand(hero,13,spades), hand(hero,14,spades), hand(villain,10,diamonds), hand(villain,11,diamonds), hand(villain,12,diamonds), hand(villain,13,diamonds), hand(villain,14,diamonds) }
% @answer-set { category(hero,royal_flush), category(villain,royal_flush), hand(hero,10,spades), hand(hero,11,spades), hand(hero,12,spades), hand(hero,13,spades), hand(hero,14,spades), hand(villain,10,hearts), hand(villain,11,hearts), hand(villain,12,hearts), hand(villain,13,hearts), hand(villain,14,hearts) }

#include "../../../domains/draw-poker/variant-01.lp".

player(hero; villain).

required(hero,royal_flush).
required(villain,royal_flush).
