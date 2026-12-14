% Scenario 01: Eight vertices with no red three and no blue four.
% @expect sat
%
% Origin: constructed.
% Scale:  n, the number of vertices. The expectation holds at every n up to 8.
% Known:  by argument.
% Source: Greenwood and Gleason (1955): the Ramsey number of 3 and 4 is 9.
%
% Below the Ramsey number a coloring exists. Put the eight vertices in a ring,
% and color red the pairs one step apart and the pairs opposite each other.
% Three vertices are apart by steps round the ring that sum to 8; a red pair is
% 1, 4 or 7 steps apart, and no three of those numbers sum to 8: no red three.
% Four vertices with no red pair have no two neighbors on the ring, so they are
% every second vertex, and two of those are opposite: no blue four. Fewer
% vertices keep a part of this coloring.

#include "../../../domains/ramsey-graphs/variant-02.lp".

#const n = 8.

vertex(1..n).
