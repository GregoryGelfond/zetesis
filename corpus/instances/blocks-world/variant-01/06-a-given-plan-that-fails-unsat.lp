% Instance 06: A given plan for the Sussman anomaly that cannot be carried
% out.
% @expect unsat
%
% The second move takes a while c is still on it. An action that the laws make
% impossible and that is stated to occur is a contradiction, so there is no
% answer set.

#include "../../../domains/blocks-world/variant-01.lp".

block(a; b; c).

% c stands on a; b stands alone.
initially(on(c,a); on(a,table); on(b,table)).

% One tower: a on b on c.
finally(on(a,b); on(b,c)).

#const moves = 3.

horizon(moves).

% The plan to verify.
plan(move(b,c), 0).
plan(move(a,b), 1).
