% Scenario 06: No cover of the Petersen graph with five vertices.
% @expect unsat
%
% Origin: written.
% Scale:  fixed, at 10 vertices and 15 edges.
% Known:  by the definition.
%
% A vertex covers three edges. Five vertices cover fifteen only if no edge is
% covered twice, that is if no two of the five are joined, and the Petersen
% graph has no five such vertices.

#include "../../../domains/vertex-cover/variant-01.lp".
#include "../../../shared/graphs/petersen.lp".

size(5).
