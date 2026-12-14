% Scenario 06: The two paths between opposite corners of the grid of side 3.
% @expect sat
% @count 2
% @answer-set { next((1,1),(1,2)), next((1,2),(1,3)), next((1,3),(2,3)),
%               next((2,3),(2,2)), next((2,2),(2,1)), next((2,1),(3,1)),
%               next((3,1),(3,2)), next((3,2),(3,3)) }
% @answer-set { next((1,1),(2,1)), next((2,1),(3,1)), next((3,1),(3,2)),
%               next((3,2),(2,2)), next((2,2),(1,2)), next((1,2),(1,3)),
%               next((1,3),(2,3)), next((2,3),(3,3)) }
%
% Origin: constructed.
% Scale:  k, where the side of the grid is 2k + 1. The expectation holds at
%         every k; the count and the paths are those of k = 1.
% Known:  by argument.
%
% Go along the first row, back along the second, and so on: with an odd
% number of rows the path ends in the opposite corner. The same by columns is
% a second path, the mirror image of the first.
%
% The grid of side 3 has no other. Let the path go first to the cell (1,2);
% the other case is the mirror image. The corner (1,3) has two neighbors and is
% no end, so the path goes on to (1,3) and (2,3). The corner (3,3) is the end,
% so the path goes on to the middle. From the middle it can go to (2,1) or to
% (3,2). After (3,2) it must take (3,1) and (2,1), where it stops short of
% the end. So it goes to (2,1), (3,1), (3,2) and the end.

#include "../../../domains/hamiltonian-path/variant-01.lp".
#include "../../../shared/graphs/odd-grid.lp".

#const k = 1.

start((1,1)).
end((2*k+1,2*k+1)).
