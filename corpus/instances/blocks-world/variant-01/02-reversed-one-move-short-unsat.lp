% Instance 02: No plan of two moves turns the tower of three upside down.
% @expect unsat
%
% All three blocks must end on another location than they start on, and a move
% changes the place of one block.

#include "../../../domains/blocks-world/variant-01.lp".

block(a; b; c).

% One tower: a on b on c.
initially(on(a,b); on(b,c); on(c,table)).

% The same tower upside down.
finally(on(c,b); on(b,a)).

#const moves = 2.

horizon(moves).
