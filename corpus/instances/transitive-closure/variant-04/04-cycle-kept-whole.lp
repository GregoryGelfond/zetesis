% Scenario 04: A cycle kept whole.
% @expect sat
% @count 1
% @answer-set { kept(1,2), kept(2,3), kept(3,4), kept(4,5), kept(5,1) }
%
% Origin: constructed.
% Scale:  n, the number of vertices. At every n there is one answer, which
%         keeps all n edges; the one shown is that of n = 5.
% Known:  by argument and by the definition.
% Rests on: instances/transitive-closure/variant-03/04-cycle-kept-whole.lp.
%
% The case of scenario 04 of variant-03, for the encoding path by path. The
% answer sets are the same; the encoding says why.
%
% The two forms are far apart on a cycle. At size n the ground program has
% n * n * n instances of the recursive rule, where that of variant-03 has
% n * n. With clingo 5.8.3 the cost is more than the size (measured
% 2026-12-05): it finds the answer at once, then needs about 5 seconds at
% n = 20 to show that there is no other, and at n = 30 it had not ended after
% a minute. Variant-03 takes a hundredth of a second at n = 100.

#include "../../../domains/transitive-closure/variant-04.lp".
#include "../../../shared/graphs/cycle.lp".

#const n = 5.

wanted(1, 1).
