% Scenario 01: Across in seven crossings.
% @expect sat
% @count 2
%
% Origin: written.
% Scale:  fixed, at 7 crossings.
% Known:  by clingo alone.
%
% The goat goes first, comes back once, and goes last; between, the wolf and
% the cabbage cross in either order. Those are the two ways.

#include "../../../domains/wolf-goat-cabbage/variant-01.lp".

horizon(7).
