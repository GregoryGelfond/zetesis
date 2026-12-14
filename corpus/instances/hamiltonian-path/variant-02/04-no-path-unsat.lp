% Scenario 04: No path, whatever the edges cost.
% @expect unsat
%
% Origin: constructed.
% Scale:  n, the number of vertices. The expectation holds at every n above 3.
% Known:  by argument and by the definition.
% Rests on: instances/hamiltonian-path/variant-01/03-cycle-apart-unsat.lp.
%
% The case of scenario 03 of variant-01, with a cost of 1 on every edge. A
% cost makes no path.

#include "../../../domains/hamiltonian-path/variant-02.lp".
#include "../../../shared/graphs/cycle.lp".

#const n = 5.

cost(X, Y, 1) :- edge(X, Y, _).

start(1).
end(3).
