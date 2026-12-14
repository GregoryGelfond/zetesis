% Scenario 02: The two tours of a cycle.
% @expect sat
% @count 2
%
% Origin: constructed.
% Scale:  n, the number of vertices. The expectation holds at every n.
% Known:  by argument.
%
% A cycle is its own only tour, and a tour has a direction: there are exactly
% two.

#include "../../../domains/hamiltonian-cycle/variant-01.lp".
#include "../../../shared/graphs/cycle.lp".

#const n = 5.

start(1).
