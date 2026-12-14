% Scenario 03: The tours of the square grid of even side.
% @expect sat
% @count 6
%
% Origin: constructed.
% Scale:  n, the side of the grid. The expectation holds at every even n; the
%         count is that of n = 4.
% Known:  by argument.
% Rests on: instances/hamiltonian-cycle/variant-01/03-even-grid.lp.
%
% The case of scenario 03 of variant-01: its twelve tours are six cycles.

#include "../../../domains/hamiltonian-cycle/variant-03.lp".
#include "../../../shared/graphs/grid.lp".

#const n = 4.

start((1,1)).
