% Instance 08: A given plan for the Sussman anomaly that stops before the
% goal.
% @expect unsat
%
% The two moves given are possible, and they leave a on the table. With a plan
% given no other action occurs, so the goal is not reached and there is no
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
plan(move(c,table), 0).
plan(move(b,c), 1).
