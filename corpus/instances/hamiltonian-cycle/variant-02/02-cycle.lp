% Scenario 02: The two tours of a cycle.
% @expect sat
% @count 2
%
% Origin: constructed.
% Scale:  n, the number of vertices. The expectation holds at every n.
% Known:  by argument.
% Rests on: instances/hamiltonian-cycle/variant-01/02-cycle.lp.
%
% The case of scenario 02 of variant-01, for the encoding by positions.

#include "../../../domains/hamiltonian-cycle/variant-02.lp".
#include "../../../shared/graphs/cycle.lp".

#const n = 5.

start(1).
