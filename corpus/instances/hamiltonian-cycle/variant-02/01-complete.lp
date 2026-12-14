% Scenario 01: The tours of the complete graph.
% @expect sat
% @count 120
%
% Origin: constructed.
% Scale:  n, the number of vertices. The count is that of n = 6.
% Known:  by argument.
% Rests on: instances/hamiltonian-cycle/variant-01/01-complete.lp.
%
% The case of scenario 01 of variant-01, for the encoding by positions.

#include "../../../domains/hamiltonian-cycle/variant-02.lp".
#include "../../../shared/graphs/complete.lp".

#const n = 6.

start(1).
