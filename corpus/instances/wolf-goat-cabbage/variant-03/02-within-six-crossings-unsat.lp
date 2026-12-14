% Scenario 02: No plan within six crossings, so no shortest one.
% @expect unsat
%
% Origin: written.
% Scale:  fixed, at a horizon of 6 crossings.
% Known:  by clingo alone.
%
% The case of scenario 02 of variant-02: what has no plan has no shortest
% plan.

#include "../../../domains/wolf-goat-cabbage/variant-03.lp".

horizon(6).
