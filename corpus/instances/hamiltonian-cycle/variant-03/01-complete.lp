% Scenario 01: The tours of the complete graph.
% @expect sat
% @count 60
%
% Origin: constructed.
% Scale:  n, the number of vertices. The count is that of n = 6.
% Known:  by argument.
% Rests on: instances/hamiltonian-cycle/variant-01/01-complete.lp.
%
% The case of scenario 01 of variant-01: its (n - 1)! tours are half as many
% cycles.

#include "../../../domains/hamiltonian-cycle/variant-03.lp".
#include "../../../shared/graphs/complete.lp".

#const n = 6.

start(1).
