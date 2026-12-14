% Scenario 01: One hole too few.
% @expect unsat
%
% Origin: constructed, from the pigeonhole principle.
% Scale:  n, the number of pigeons. The expectation holds at every n of one
%         or more.
% Known:  by argument and by the definition.
% Rests on: instances/pigeonhole/variant-02/01-one-hole-short-unsat.lp.
%
% The case of scenario 01 of variant-02. variant-03 is variant-02 with a rule
% that defines follows/2 from the holes alone and a constraint, which can only
% take answer sets away; variant-02 has none here, and neither has variant-03.

#include "../../../domains/pigeonhole/variant-03.lp".

#const n = 4.

pigeon(1..n).
hole(1..n-1).
