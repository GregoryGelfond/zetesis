% Instance 07: A tower of six, turned upside down in six moves.
% @expect sat
% @count 1
% @answer-set { occurs_at(move(a,table),0), occurs_at(move(b,a),1),
%               occurs_at(move(c,b),2), occurs_at(move(d,c),3),
%               occurs_at(move(e,d),4), occurs_at(move(f,e),5) }
%
% As instance 01 at twice the height: every block but the lowest is moved
% once, from the top down, and the order is forced.

#include "../../../domains/blocks-world/variant-01.lp".

block(a; b; c; d; e; f).

% One tower: a on b on c on d on e on f.
initially(on(a,b); on(b,c); on(c,d); on(d,e); on(e,f); on(f,table)).

% The same tower upside down.
finally(on(f,e); on(e,d); on(d,c); on(c,b); on(b,a)).

#const moves = 6.

horizon(moves).
