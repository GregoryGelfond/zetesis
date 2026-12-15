% Scenario 03: No labelling of the cycle on five vertices.
% @expect unsat
%
% Origin: constructed, from a count of parities.
% Scale:  n, the number of vertices. The expectation holds whenever n leaves
%         1 or 2 on division by 4.
% Known:  by argument.
%
% Around a cycle, the difference across an edge has the parity of the sum of
% its two numbers. Each number is in two edges, so the differences add up to an
% even number. In a graceful labelling they are the numbers 1 to n, which add
% up to n(n+1)/2. That is 15 for n = 5, an odd number.

#include "../../../domains/graceful-graphs/variant-01.lp".
#include "../../../shared/graphs/cycle.lp".

#const n = 5.
