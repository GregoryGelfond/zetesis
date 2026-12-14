% Scenario 02: Six vertices always have a triangle of one color.
% @expect unsat
%
% Origin: constructed, from Ramsey's theorem.
% Scale:  n, the number of vertices. The expectation holds at every n from 6 on.
% Known:  by argument.
%
% Of the five pairs at one vertex three have one color, say red. If two of
% their other ends are joined in red, they and the vertex make a red triangle;
% if none are, the three ends make a blue one.

#include "../../../domains/ramsey-graphs/variant-01.lp".

#const n = 6.

vertex(1..n).
