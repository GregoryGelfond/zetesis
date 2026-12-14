% Scenario 03: A cover of a cycle of odd length.
% @expect sat
% @count 5
%
% Origin: constructed.
% Scale:  n, the number of vertices. The expectation holds at every odd n;
%         the count is that of n = 5.
% Known:  by argument and by the definition.
%
% Every other vertex round the cycle, and one more where the count does not
% close: (n + 1) / 2 vertices. The odd one may fall at any of n places. Every
% cover of that size is of this kind: no two of the (n - 1) / 2 vertices left
% out are neighbors, so each is followed by a chosen one, which takes n - 1
% vertices and leaves one chosen vertex spare.

#include "../../../domains/vertex-cover/variant-01.lp".
#include "../../../shared/graphs/cycle.lp".

#const n = 5.

size((n+1)/2).
