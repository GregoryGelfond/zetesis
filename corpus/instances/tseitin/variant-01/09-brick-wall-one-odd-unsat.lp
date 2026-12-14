% Scenario 09: One odd vertex on a wall of bricks.
% @expect unsat
%
% Origin: constructed.
% Scale:  n, the side of the wall, an even number from 4 on. The expectation
%         holds at every such n.
% Known:  by argument.
% Rests on: instances/tseitin/variant-01/02-petersen-one-odd-unsat.lp.
%
% The case of scenario 02 on a graph that grows and whose vertices all have
% three edges.

#include "../../../domains/tseitin/variant-01.lp".
#include "../../../shared/graphs/brick-wall.lp".

#const n = 4.

odd((0,0)).
