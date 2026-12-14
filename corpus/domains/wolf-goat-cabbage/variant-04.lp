% The wolf, the goat and the cabbage in AL, within the least horizon.
%
% The planning problem of variant-02 with its horizon no longer given: the
% horizon is chosen, up to a limit, and the least one within which there is a
% plan is asked for. The plans are the shortest plans of variant-03. What
% differs is what is minimized: there a count of actions, here a chosen
% number, on which the steps themselves depend.
%
% Assumed inputs (supplied by a separate instance file):
%   limit(M)   "the horizon is at most M."

#defined limit/1.

#include "variant-02.lp".

% horizon(N): the horizon is N.
1 { horizon(1..M) } 1 :- limit(M).

% Solver directives

% The smaller the horizon the better.
#minimize{ N : horizon(N) }.

#show horizon/1.
