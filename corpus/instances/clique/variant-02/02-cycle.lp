% Scenario 02: The largest cliques of a cycle of four or more vertices.
% @expect sat
% @cost { -2 }
% @count optimal 5
%
% Origin: constructed.
% Scale:  n, the number of vertices. The cost holds at every n above 3; the
%         count is that of n = 5.
% Known:  by argument and by the definition.
% Rests on: instances/clique/variant-01/03-cycle-no-triangle.lp.
%
% A cycle of four or more vertices has no three that are pairwise joined
% (scenario 03 of variant-01). So its largest cliques are its edges, and it
% has n of them.

#include "../../../domains/clique/variant-02.lp".
#include "../../../shared/graphs/cycle.lp".

#const n = 5.
