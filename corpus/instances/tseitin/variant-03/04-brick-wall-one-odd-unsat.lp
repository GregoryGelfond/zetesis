% Scenario 04: One odd vertex on a wall of bricks.
% @expect unsat
%
% Origin: constructed.
% Scale:  n, the side of the wall, an even number from 4 on. The expectation
%         holds at every such n.
% Known:  by argument.
% Rests on: instances/tseitin/variant-01/09-brick-wall-one-odd-unsat.lp.
%
% The case of scenario 09 of variant-01.

#include "../../../domains/tseitin/variant-03.lp".
#include "../../../shared/graphs/brick-wall.lp".

#const n = 4.

odd((0,0)).
