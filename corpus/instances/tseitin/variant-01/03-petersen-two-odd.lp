% Scenario 03: Two odd vertices.
% @expect sat
% @count 64
%
% Origin: constructed.
% Scale:  fixed, at 10 vertices and 15 edges.
% Known:  by argument.
% Rests on: instances/tseitin/variant-01/01-petersen-all-even.lp.
%
% With two vertices marked odd the sum is even again. A path from one to the
% other is a choice, and every choice differs from it by an even subgraph: as
% many as in scenario 01.

#include "../../../domains/tseitin/variant-01.lp".
#include "../../../shared/graphs/petersen.lp".

odd(o1).
odd(o3).
