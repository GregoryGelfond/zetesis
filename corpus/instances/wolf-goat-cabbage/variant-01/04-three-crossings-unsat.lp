% Scenario 04: No way across in three crossings.
% @expect unsat
%
% Origin: constructed.
% Scale:  fixed, at 3 crossings.
% Known:  by argument and by the definition.
%
% Of three crossings the first and the third go to the far bank and the second
% comes back. The farmer takes at most one item on a crossing, and what he does
% not take stays where it is, so at most two items are on the far bank after
% the third crossing, and the three must be.

#include "../../../domains/wolf-goat-cabbage/variant-01.lp".

horizon(3).
