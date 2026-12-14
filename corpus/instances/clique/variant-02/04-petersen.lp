% Scenario 04: The largest cliques of the Petersen graph.
% @expect sat
% @cost { -2 }
% @count optimal 15
%
% Origin: written.
% Scale:  fixed, at 10 vertices and 15 edges.
% Known:  by argument and by the definition.
% Rests on: instances/clique/variant-01/03-cycle-no-triangle.lp.
%
% The Petersen graph has no three vertices that are pairwise joined. Three
% outer vertices are not, since the outer cycle has five vertices, and three
% inner ones are not, since the star is a cycle of five as well (scenario 03
% of variant-01). An outer vertex is joined to one inner vertex only, and an
% inner vertex to one outer vertex only, so no such three are of both kinds.
% The largest cliques are then the fifteen edges.

#include "../../../domains/clique/variant-02.lp".
#include "../../../shared/graphs/petersen.lp".
