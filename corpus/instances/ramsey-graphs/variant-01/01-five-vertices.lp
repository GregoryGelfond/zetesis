% Scenario 01: Five vertices without a triangle of one color.
% @expect sat
% @count 12
%
% Origin: constructed.
% Scale:  n, the number of vertices. The expectation holds at every n up to 5;
%         the count is that of n = 5.
% Known:  by argument.
%
% Put five vertices in a ring, color the ring red and the star inside it blue:
% neither has a triangle. Every coloring is of this kind. No vertex has three
% pairs of one color: their three other ends would make a triangle, of that
% color with the vertex or of the other color among themselves. So every vertex
% has two red pairs and two blue. The red pairs then make rings, and five
% vertices are too few for two rings: there is one red ring through all five,
% and the star inside it is blue. Five vertices have 4! / 2 = 12 rings.

#include "../../../domains/ramsey-graphs/variant-01.lp".

#const n = 5.

vertex(1..n).
