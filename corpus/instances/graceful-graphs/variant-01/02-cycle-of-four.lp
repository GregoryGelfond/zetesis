% Scenario 02: The labellings of the cycle on four vertices.
% @expect sat
% @count 16
%
% Origin: constructed.
% Scale:  n, the number of vertices. A cycle has a graceful labelling exactly
%         when n leaves 0 or 3 on division by 4; the count is that of n = 4.
% Known:  the expectation by a known result (Rosa, 1967); the count by clingo
%         alone.

#include "../../../domains/graceful-graphs/variant-01.lp".
#include "../../../shared/graphs/cycle.lp".

#const n = 4.
