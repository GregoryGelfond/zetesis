% Scenario 03: The shortest plans within a long horizon.
% @expect sat
% @cost { 7 }
% @count optimal 2
%
% Origin: constructed.
% Scale:  n, the horizon. The cost and the count are the same at every n of
%         seven or more.
% Known:  by clingo alone.
%
% Seven crossings are the fewest and two plans have seven (scenario 01),
% however long the horizon. The answer does not change with n; the program
% grows with it, and so may the work of a minimization that starts from a long
% plan.

#include "../../../domains/wolf-goat-cabbage/variant-03.lp".

#const n = 31.

horizon(n).
