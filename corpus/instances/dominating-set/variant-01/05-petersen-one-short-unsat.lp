% Scenario 05: No two vertices dominate the Petersen graph.
% @expect unsat
%
% Origin: written.
% Scale:  fixed, at 10 vertices and 15 edges.
% Known:  by the definition.
%
% A vertex dominates itself and its three neighbors, so two vertices dominate
% at most eight of the ten.

#include "../../../domains/dominating-set/variant-01.lp".
#include "../../../shared/graphs/petersen.lp".

size(2).
