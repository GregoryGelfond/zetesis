% Scenario 02: A line kept whole.
% @expect sat
% @count 1
% @answer-set { kept(1,2), kept(2,3), kept(3,4), kept(4,5) }
%
% Origin: constructed.
% Scale:  n, the number of vertices. At every n there is one answer, which
%         keeps all n - 1 edges; the one shown is that of n = 5.
% Known:  by argument and by the definition.
% Rests on: instances/transitive-closure/variant-03/02-line-kept-whole.lp.
%
% The case of scenario 02 of variant-03, for the encoding path by path. The
% answer sets are the same; the encoding says why.
%
% This is the case to time against variant-03: it has one answer at every
% size. At size n the ground program has an instance of the recursive rule
% for each X < Y < Z, n(n-1)(n-2)/6 of them.

#include "../../../domains/transitive-closure/variant-04.lp".
#include "../../../shared/graphs/line.lp".

#const n = 5.

wanted(1, n).
