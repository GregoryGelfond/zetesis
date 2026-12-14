% Scenario 04: The Petersen graph needs three colors.
% @expect sat
% @cost { 3 }
% @count optimal 20
%
% Origin: written.
% Scale:  fixed, at 10 vertices and 15 edges.
% Known:  by clingo alone.
%
% The case of scenario 04 of variant-03, with a count. By clingo's count the
% graph has 120 colorings with three given colors (scenario 01 of variant-01),
% which are 20 colorings under six namings each.

#include "../../../domains/graph-colouring/variant-04.lp".
#include "../../../shared/graphs/petersen.lp".
