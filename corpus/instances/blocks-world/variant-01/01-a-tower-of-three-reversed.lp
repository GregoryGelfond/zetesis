% Instance 01: A tower of three, turned upside down in three moves.
% @expect sat
% @count 1
% @answer-set { occurs_at(move(a,table),0), occurs_at(move(b,a),1),
%               occurs_at(move(c,b),2) }
%
% Each block but the lowest must be moved once, so three moves are needed, and
% their order is forced: a to the table, b onto a, c onto b.

#include "../../../domains/blocks-world/variant-01.lp".

block(a; b; c).

% One tower: a on b on c.
initially(on(a,b); on(b,c); on(c,table)).

% The same tower upside down.
finally(on(c,b); on(b,a)).

#const moves = 3.

horizon(moves).
