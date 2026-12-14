% Instance 09: A given plan for the Sussman anomaly that moves a block after
% the goal is reached.
% @expect unsat
%
% The first three moves reach the goal, and the fourth takes a off b again. A
% plan has no action once the goal is reached, so there is no answer set.

#include "../../../domains/blocks-world/variant-01.lp".

block(a; b; c).

% c stands on a; b stands alone.
initially(on(c,a); on(a,table); on(b,table)).

% One tower: a on b on c.
finally(on(a,b); on(b,c)).

#const moves = 4.

horizon(moves).

% The plan to verify.
plan(move(c,table), 0).
plan(move(b,c), 1).
plan(move(a,b), 2).
plan(move(a,table), 3).
