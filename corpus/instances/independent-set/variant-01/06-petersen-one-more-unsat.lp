% Scenario 06: No five independent vertices in the Petersen graph.
% @expect unsat
%
% Origin: written.
% Scale:  fixed, at 10 vertices and 15 edges.
% Known:  by the definition.
%
% The outer five-cycle holds at most two vertices with no two joined, and so
% does the inner one.

#include "../../../domains/independent-set/variant-01.lp".
#include "../../../shared/graphs/petersen.lp".

size(5).
