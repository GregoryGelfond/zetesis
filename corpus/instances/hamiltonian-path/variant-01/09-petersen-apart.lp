% Scenario 09: A path through the Petersen graph between two vertices apart.
% @expect sat
%
% Origin: written.
% Scale:  fixed, at 10 vertices and 15 edges.
% Known:  by argument.
%
% The vertices o1 and o3 are not joined, and a path goes from one to the other
% through every vertex: o1, o2, i2, i4, i1, i3, i5, o5, o4, o3.

#include "../../../domains/hamiltonian-path/variant-01.lp".
#include "../../../shared/graphs/petersen.lp".

start(o1).
end(o3).
