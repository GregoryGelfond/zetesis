% Scenario 04: No tour of the square grid of odd side.
% @expect unsat
%
% Origin: constructed, from a count of colors.
% Scale:  k, where the side of the grid is 2k + 1. The expectation holds at
%         every k.
% Known:  by argument.
% Rests on: instances/hamiltonian-cycle/variant-01/04-odd-grid-unsat.lp.
%
% The case of scenario 04 of variant-01, for the encoding by positions.

#include "../../../domains/hamiltonian-cycle/variant-02.lp".
#include "../../../shared/graphs/odd-grid.lp".

#const k = 1.

start((1,1)).
