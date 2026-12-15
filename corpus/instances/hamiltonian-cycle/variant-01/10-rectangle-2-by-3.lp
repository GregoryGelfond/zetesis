% Scenario 10: The tours of the grid of 2 rows and 3 columns.
% @expect sat
% @count 2
% @answer-set { next((1,1),(1,2)), next((1,2),(1,3)), next((1,3),(2,3)), next((2,3),(2,2)), next((2,2),(2,1)), next((2,1),(1,1)) }
% @answer-set { next((1,1),(2,1)), next((2,1),(2,2)), next((2,2),(2,3)), next((2,3),(1,3)), next((1,3),(1,2)), next((1,2),(1,1)) }
%
% Origin: constructed.
% Scale:  fixed, at 6 cells.
% Known:  by argument.
%
% The four corners have two neighbors each, so both edges at each corner are
% on a tour. Those are six of the seven edges, and they make the outline. The
% outline is a tour, in one direction or the other.

#include "../../../domains/hamiltonian-cycle/variant-01.lp".
#include "../../../shared/graphs/rectangle.lp".

#const rows = 2.
#const columns = 3.

start((1,1)).
