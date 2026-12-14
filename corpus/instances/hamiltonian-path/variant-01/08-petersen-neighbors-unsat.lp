% Scenario 08: No path through the Petersen graph between two neighbors.
% @expect unsat
%
% Origin: written.
% Scale:  fixed, at 10 vertices and 15 edges.
% Known:  by clingo alone.
%
% A path from o1 to o2 through every vertex would close to a tour with the
% edge that joins the two. The Petersen graph has no tour: scenario 05 of the
% Hamiltonian cycle, which is known by clingo alone, and so is this case.

#include "../../../domains/hamiltonian-path/variant-01.lp".
#include "../../../shared/graphs/petersen.lp".

start(o1).
end(o2).
