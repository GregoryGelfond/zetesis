% Scenario 01: The even subgraphs of the Petersen graph.
% @expect sat
% @count 64
%
% Origin: constructed.
% Scale:  fixed, at 10 vertices and 15 edges.
% Known:  by argument.
%
% No vertex is marked odd. Take a spanning tree: it has 9 of the 15 edges.
% Choose among the other 6 freely; the edges of the tree then follow, one
% after another from its leaves inward, and the last vertex comes out right
% because the marks add up to an even number. That is 2 to the 6 choices.

#include "../../../domains/tseitin/variant-01.lp".
#include "../../../shared/graphs/petersen.lp".
