% Instance 04: The Sussman anomaly, with at most five moves.
% @expect sat
% @count 13
%
% One plan has three moves, two have four and ten have five; the longer ones
% make a move that does not help and then repair it. The counts are clingo's.

#include "../../../domains/blocks-world/variant-01.lp".

block(a; b; c).

% c stands on a; b stands alone.
initially(on(c,a); on(a,table); on(b,table)).

% One tower: a on b on c.
finally(on(a,b); on(b,c)).

#const moves = 5.

horizon(moves).
