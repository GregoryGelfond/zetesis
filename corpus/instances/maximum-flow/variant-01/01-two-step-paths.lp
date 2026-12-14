% Scenario 01: The flow along paths of two edges.
% @expect sat
% @cost { -9 }
% @count optimal 1
%
% Origin: constructed.
% Scale:  n, the number of paths. The cost is that of n = 5.
% Known:  by argument.
%
% A path carries the lesser of its two capacities, and the paths share nothing.
% The flow is the sum of those, 1 + 2 + 3 + 2 + 1 for five paths, and it is the
% only one: the sum is reached only when each path carries its most, and what a
% path carries is the flow of both its edges.

#include "../../../domains/maximum-flow/variant-01.lp".
#include "../../../shared/networks/two-step-paths.lp".

#const n = 5.
