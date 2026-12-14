% Scenario 02: No way across in at most six crossings.
% @expect unsat
%
% Origin: written.
% Scale:  fixed, at a horizon of 6 crossings.
% Known:  by clingo alone.
%
% Seven crossings are the fewest: clingo finds no plan of six or fewer. The
% planning module asks for at most the horizon, so this one case stands for
% scenarios 02 and 03 of variant-01.

#include "../../../domains/wolf-goat-cabbage/variant-02.lp".

horizon(6).
