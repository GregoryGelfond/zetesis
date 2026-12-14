% Scenario 03: An independent set in a cycle of odd length.
% @expect sat
% @count 5
%
% Origin: constructed.
% Scale:  n, the number of vertices. The expectation holds at every odd n;
%         the count is that of n = 5.
% Known:  by argument and by the definition.
%
% Every other vertex round the cycle, stopping one short of where the count
% would close: (n - 1) / 2 vertices. The gap may fall at any of n places. Every
% set of that size is of this kind: each chosen vertex is followed by one left
% out, which takes n - 1 vertices and leaves one spare, the gap.

#include "../../../domains/independent-set/variant-01.lp".
#include "../../../shared/graphs/cycle.lp".

#const n = 5.

size((n-1)/2).
