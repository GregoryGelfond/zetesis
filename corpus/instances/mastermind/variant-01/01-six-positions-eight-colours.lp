% Instance 01: Six positions, eight colours and one scored guess. The guess
% 1 2 3 3 4 5 scored no exact peg and three misplaced pegs.
% @expect sat
% @count 45832
% @answer-set { code(1,2), code(2,1), code(3,1), code(4,1), code(5,1), code(6,4) }
% @answer-set { code(1,2), code(2,1), code(3,1), code(4,1), code(5,2), code(6,3) }
% @answer-set { code(1,2), code(2,1), code(3,1), code(4,1), code(5,3), code(6,1) }
% @answer-set { code(1,2), code(2,1), code(3,1), code(4,1), code(5,3), code(6,2) }
% @answer-set { code(1,2), code(2,3), code(3,1), code(4,6), code(5,6), code(6,6) }
%
% Each answer set is one code, shown as six code/2 atoms. Of the 8^6 = 262144
% codes, 45832 give the guess this score, too many to list here. The contract
% names 5 of them, chosen so that every other order of the guess's pegs
% refuses at least one.

#include "../../../domains/mastermind/variant-01.lp".

#const colours = 8.

position(1..6).
colour(1..colours).

% guess(G,P,C): guess 1 is 1 2 3 3 4 5.
guess(1,1,1). guess(1,2,2). guess(1,3,3).
guess(1,4,3). guess(1,5,4). guess(1,6,5).

score(1,0,3).
