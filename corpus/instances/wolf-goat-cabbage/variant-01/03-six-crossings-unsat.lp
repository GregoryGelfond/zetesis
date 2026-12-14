% Scenario 03: No way across in an even number of crossings.
% @expect unsat
%
% Origin: constructed.
% Scale:  fixed, at 6 crossings. The expectation holds at every even number.
% Known:  by argument.
%
% After an even number of crossings the farmer is back on the near bank, and
% the three cannot be together on the far bank without him.

#include "../../../domains/wolf-goat-cabbage/variant-01.lp".

horizon(6).
