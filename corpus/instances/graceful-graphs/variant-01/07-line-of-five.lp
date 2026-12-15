% Scenario 07: The labellings of the line of five vertices.
% @expect sat
% @count 8
%
% Origin: constructed.
% Scale:  n, the number of vertices. Every line has a graceful labelling; the
%         count is that of n = 5.
% Known:  the expectation by argument; the count by clingo alone.
%
% Number the vertices along the line 0, n-1, 1, n-2 and so on. The differences
% are then n-1, n-2, down to 1.

#include "../../../domains/graceful-graphs/variant-01.lp".
#include "../../../shared/graphs/line.lp".

#const n = 5.
