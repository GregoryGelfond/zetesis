% Scenario 02: No horizon up to six crossings has a plan.
% @expect unsat
%
% Origin: written.
% Scale:  fixed, at a limit of 6 crossings.
% Known:  by clingo alone.
%
% The case of scenario 02 of variant-02, at every horizon up to the limit.

#include "../../../domains/wolf-goat-cabbage/variant-04.lp".

limit(6).
