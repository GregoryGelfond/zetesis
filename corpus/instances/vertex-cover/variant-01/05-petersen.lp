% Scenario 05: A cover of the Petersen graph.
% @expect sat
% @count 5
%
% Origin: written.
% Scale:  fixed, at 10 vertices and 15 edges.
% Known:  by the definition.
%
% Six vertices cover the fifteen edges of the Petersen graph, in five ways.

#include "../../../domains/vertex-cover/variant-01.lp".
#include "../../../shared/graphs/petersen.lp".

size(6).
