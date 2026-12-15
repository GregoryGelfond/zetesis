% Scenario 06: One odd vertex on the wall of bricks of side 6.
% @expect unsat
%
% Origin: constructed.
% Scale:  n, the side of the wall, an even number from 4 on. The expectation
%         holds at every such n.
% Known:  by argument.
% Rests on: instances/tseitin/variant-01/09-brick-wall-one-odd-unsat.lp.
%
% The case of scenario 09 of variant-01.
%
% The case of scenario 04 at n = 6, a size fixed for the batch `panel`.

#include "../../../domains/tseitin/variant-03.lp".
#include "../../../shared/graphs/brick-wall.lp".

#const n = 6.

odd((0,0)).
