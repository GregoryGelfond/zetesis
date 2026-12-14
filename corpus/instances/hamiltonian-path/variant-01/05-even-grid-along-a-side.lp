% Scenario 05: A path between two corners on one side of a grid of even side.
% @expect sat
%
% Origin: constructed.
% Scale:  n, the side of the grid. The expectation holds at every even n.
% Known:  by argument.
%
% Go down the first column, up the second, down the third, and so on. With an
% even number of columns the path comes up the last one and ends in its top
% cell, the corner (1,n).

#include "../../../domains/hamiltonian-path/variant-01.lp".
#include "../../../shared/graphs/grid.lp".

#const n = 4.

start((1,1)).
end((1,n)).
