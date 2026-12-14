% Scenario 03: Two odd vertices.
% @expect sat
% @count 64
%
% Origin: constructed.
% Scale:  fixed, at 10 vertices and 15 edges.
% Known:  by argument and by the definition.
% Rests on: instances/tseitin/variant-01/03-petersen-two-odd.lp.
%
% The case of scenario 03 of variant-01.

#include "../../../domains/tseitin/variant-03.lp".
#include "../../../shared/graphs/petersen.lp".

odd(o1).
odd(o3).
