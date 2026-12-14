% Scenario 04: A dominating set of the Petersen graph.
% @expect sat
% @count 10
%
% Origin: written.
% Scale:  fixed, at 10 vertices and 15 edges.
% Known:  by the definition.
%
% Three vertices dominate the Petersen graph, in ten ways.

#include "../../../domains/dominating-set/variant-01.lp".
#include "../../../shared/graphs/petersen.lp".

size(3).
