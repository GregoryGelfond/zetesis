% Scenario 01: Across in at most seven crossings.
% @expect sat
% @count 2
% @answer-set { occurs_at(ferry(goat),0), occurs_at(cross,1),
%               occurs_at(ferry(wolf),2), occurs_at(ferry(goat),3),
%               occurs_at(ferry(cabbage),4), occurs_at(cross,5),
%               occurs_at(ferry(goat),6) }
% @answer-set { occurs_at(ferry(goat),0), occurs_at(cross,1),
%               occurs_at(ferry(cabbage),2), occurs_at(ferry(goat),3),
%               occurs_at(ferry(wolf),4), occurs_at(cross,5),
%               occurs_at(ferry(goat),6) }
%
% Origin: written.
% Scale:  fixed, at a horizon of 7 crossings.
% Known:  by clingo alone.
%
% The goat goes first, comes back once, and goes last; between, the wolf and
% the cabbage cross in either order, and twice the farmer comes back alone. No
% plan is shorter (scenario 02), so the plans of at most seven crossings are
% these two.

#include "../../../domains/wolf-goat-cabbage/variant-02.lp".

horizon(7).
