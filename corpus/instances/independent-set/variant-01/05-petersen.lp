% Scenario 05: An independent set in the Petersen graph.
% @expect sat
% @count 5
%
% Origin: written.
% Scale:  fixed, at 10 vertices and 15 edges.
% Known:  by the definition.
%
% Four vertices of the Petersen graph with no two joined, in five ways.

#include "../../../domains/independent-set/variant-01.lp".
#include "../../../shared/graphs/petersen.lp".

size(4).
