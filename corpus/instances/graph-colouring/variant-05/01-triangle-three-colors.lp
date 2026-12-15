% Scenario 01: The triangle with three colors.
% @expect sat
% @count 6
%
% Origin: the case of the ASP Competition 2013 that clingo's tests hold.
% Scale:  fixed, at 3 vertices and 3 edges.
% Known:  by argument, and by the count that clingo's test asserts.
%
% The three vertices are joined in pairs, so they have three different colors,
% in 6 orders.

#include "../../../domains/graph-colouring/variant-05.lp".
#include "../../../shared/graphs/complete.lp".

#const n = 3.

color(red; green; blue).
