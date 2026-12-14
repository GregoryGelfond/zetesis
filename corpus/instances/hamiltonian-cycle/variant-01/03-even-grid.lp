% Scenario 03: The tours of the square grid of even side.
% @expect sat
% @count 12
%
% Origin: constructed.
% Scale:  n, the side of the grid. The expectation holds at every even n; the
%         count is that of n = 4.
% Known:  by argument.
%
% A grid of even side has a tour: along the first row, back and forth through
% the other rows short of the first column, and up the first column. The grid
% of side 4 has six such cycles, each toured in two directions. A cycle goes
% through all 16 points and has none inside it, so by Pick's theorem it
% encloses 16 / 2 - 1 = 7 of the 9 squares. The four corner squares are inside,
% since both edges at a corner are on the cycle. The two squares outside are
% then the middle square and the middle one of a side, in 4 ways, or the middle
% ones of two opposite sides, in 2 ways; the middle ones of two sides that meet
% would leave a point with its four squares inside. Each of the six shapes has
% one outline, through all 16 points.

#include "../../../domains/hamiltonian-cycle/variant-01.lp".
#include "../../../shared/graphs/grid.lp".

#const n = 4.

start((1,1)).
