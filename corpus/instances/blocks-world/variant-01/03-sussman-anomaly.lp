% Instance 03: The Sussman anomaly, in three moves.
% @expect sat
% @count 1
% @answer-set { occurs_at(move(c,table),0), occurs_at(move(b,c),1),
%               occurs_at(move(a,b),2) }
%
% The two parts of the goal cannot be reached one after the other: putting a
% on b first leaves b off c, and putting b on c first buries a under c. The
% one plan of three moves clears a, then builds the tower from below.

#include "../../../domains/blocks-world/variant-01.lp".

block(a; b; c).

% c stands on a; b stands alone.
initially(on(c,a); on(a,table); on(b,table)).

% One tower: a on b on c.
finally(on(a,b); on(b,c)).

#const moves = 3.

horizon(moves).
