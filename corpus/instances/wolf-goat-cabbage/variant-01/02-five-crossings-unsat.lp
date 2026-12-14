% Scenario 02: No way across in five crossings.
% @expect unsat
%
% Origin: written.
% Scale:  fixed, at 5 crossings.
% Known:  by clingo alone.
%
% Seven crossings are the fewest; clingo finds no way in five.

#include "../../../domains/wolf-goat-cabbage/variant-01.lp".

horizon(5).
