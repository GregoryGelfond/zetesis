% Scenario 03: Across in at most nine crossings.
% @expect sat
% @count 18
% @cautious { occurs_at(ferry(goat),0) }
%
% Origin: written.
% Scale:  fixed, at a horizon of 9 crossings.
% Known:  by clingo alone.
%
% The two plans of seven crossings, and the sixteen of nine that reach the
% goal only at their end; the counts are clingo's. Every plan begins with the
% goat: any other first crossing leaves an eater with its food. Variant-01
% has eighteen plans of nine crossings too, by the same count, and they are
% not the same: its other two are the plans of seven with the goat taken back
% and across once more.

#include "../../../domains/wolf-goat-cabbage/variant-02.lp".

horizon(9).
