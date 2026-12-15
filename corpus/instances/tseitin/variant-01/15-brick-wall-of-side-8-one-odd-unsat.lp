% Scenario 15: One odd vertex on the wall of bricks of side 8.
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
%
% The case of scenario 09 at n = 8, a size fixed for the batch `panel`.

#include "../../../domains/tseitin/variant-01.lp".
#include "../../../shared/graphs/brick-wall.lp".

#const n = 8.

odd((0,0)).
