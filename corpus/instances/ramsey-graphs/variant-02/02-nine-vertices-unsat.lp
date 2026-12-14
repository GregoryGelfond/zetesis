% Scenario 02: Nine vertices always have a red three or a blue four.
% @expect unsat
%
% Origin: constructed, from Ramsey's theorem.
% Scale:  n, the number of vertices. The expectation holds at every n from 9 on.
% Known:  by argument.
% Rests on: instances/ramsey-graphs/variant-01/02-six-vertices-unsat.lp.
% Source: Greenwood and Gleason (1955): the Ramsey number of 3 and 4 is 9.
%
% At the Ramsey number no coloring is left. A vertex has at most three red
% pairs: four red neighbors would be joined in blue among themselves, a blue
% four. It has at most five blue pairs: six blue neighbors hold a red three or
% a blue three (scenario 02 of variant-01), and a blue three with the vertex is
% a blue four. A vertex of nine has eight pairs, so exactly three are red. Nine
% vertices with three red pairs each make 27 ends of red pairs, an odd number,
% and every pair has two ends. A coloring of more vertices would hold one of
% nine.

#include "../../../domains/ramsey-graphs/variant-02.lp".

#const n = 9.

vertex(1..n).
