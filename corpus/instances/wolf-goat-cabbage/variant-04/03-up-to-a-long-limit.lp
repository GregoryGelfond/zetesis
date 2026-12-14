% Scenario 03: The least horizon, up to a long limit.
% @expect sat
% @cost { 7 }
% @count optimal 2
%
% Origin: constructed.
% Scale:  n, the limit. The cost and the count are the same at every n of
%         seven or more.
% Known:  by clingo alone.
%
% The least horizon with a plan is seven (scenario 01), however far the limit.
% The answer does not change with n; the program grows with the square of it,
% a step for every horizon that may be chosen.

#include "../../../domains/wolf-goat-cabbage/variant-04.lp".

#const n = 31.

limit(n).
