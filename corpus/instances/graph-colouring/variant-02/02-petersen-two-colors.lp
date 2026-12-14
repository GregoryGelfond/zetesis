% Scenario 02: The Petersen graph with two colors.
% @expect unsat
%
% Origin: written.
% Scale:  fixed, at 10 vertices and 15 edges.
% Known:  by clingo alone.
%
% The case of scenario 02 of variant-01.

#include "../../../domains/graph-colouring/variant-02.lp".
#include "../../../shared/graphs/petersen.lp".

color(red; green).
