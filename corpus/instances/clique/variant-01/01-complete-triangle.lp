% Scenario 01: A triangle in the complete graph.
% @expect sat
% @count 20
%
% Origin: constructed.
% Scale:  n, the number of vertices. The count is that of n = 6.
% Known:  by argument and by the definition.
%
% In the complete graph any three vertices form a triangle. On six vertices
% there are twenty ways to choose three.

#include "../../../domains/clique/variant-01.lp".
#include "../../../shared/graphs/complete.lp".

#const n = 6.

size(3).
