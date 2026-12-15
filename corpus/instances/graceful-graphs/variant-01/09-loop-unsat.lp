% Scenario 09: No labelling of a vertex joined to itself.
% @expect unsat
%
% Origin: constructed.
% Scale:  fixed, at 1 vertex and 1 edge.
% Known:  by argument and by the definition.
%
% The one edge must have the difference 1, and its two ends have the same
% number.

#include "../../../domains/graceful-graphs/variant-01.lp".

vertex(a).
edge(a, a, 1).
