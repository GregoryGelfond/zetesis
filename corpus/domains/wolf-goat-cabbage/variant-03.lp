% The wolf, the goat and the cabbage in AL, the shortest plans.
%
% The planning problem of variant-02 with one statement added: of the plans
% within the horizon, those of the fewest actions are asked for. The system
% description, the initial situation, the goal and the planning module stand
% as they are. The statement is the one Gelfond and Kahl (2014) give for
% finding minimal plans, in the syntax of today.
%
% Assumed inputs: those of variant-02.

#include "variant-02.lp".

% Solver directives

% The fewer actions the better.
#minimize{ 1, A, T : occurs_at(A,T) }.
