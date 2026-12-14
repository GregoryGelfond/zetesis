% Instance 05: A given plan for the Sussman anomaly reaches the goal.
% @expect sat
% @count 1
% @answer-set { occurs_at(move(c,table),0), occurs_at(move(b,c),1),
%               occurs_at(move(a,b),2) }
%
% The instance states the three moves as facts. The planning module then has
% nothing to choose: the program has an answer set exactly when the moves are
% possible in turn and reach the goal.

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
plan(move(a,b), 2).
