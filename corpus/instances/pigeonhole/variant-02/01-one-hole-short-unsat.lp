% Scenario 01: One hole too few.
% @expect unsat
%
% Origin: constructed, from the pigeonhole principle.
% Scale:  n, the number of pigeons. The expectation holds at every n of one
%         or more.
% Known:  by argument and by the definition.
% Rests on: instances/pigeonhole/variant-01/01-one-hole-short-unsat.lp.
%
% The case of scenario 01 of variant-01. Here every pigeon is in exactly one
% hole, and so in a hole, and no hole holds two: the count of pairs of that
% scenario shows that no placing does both. There is no answer set.

#include "../../../domains/pigeonhole/variant-02.lp".

#const n = 4.

pigeon(1..n).
hole(1..n-1).
