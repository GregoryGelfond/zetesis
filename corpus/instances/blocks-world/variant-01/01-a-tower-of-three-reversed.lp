% Instance 01: A tower of three, turned upside down in three moves.
% @expect sat
% @count 1
% @answer-set { occurs_at(move(a,table),0), occurs_at(move(b,a),1),
%               occurs_at(move(c,b),2) }
%
% Every block ends on another location than it starts on, so each of the three
% is moved, and the order is forced: a to the table, b onto a, c onto b.

#include "../../../domains/blocks-world/variant-01.lp".

block(a; b; c).

% One tower: a on b on c.
initially(on(a,b); on(b,c); on(c,table)).

% The same tower upside down.
finally(on(c,b); on(b,a)).

#const moves = 3.

horizon(moves).
