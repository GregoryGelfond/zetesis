% Scenario 01: The closure of a line.
% @expect sat
% @count 1
% @answer-set { reachable_from(1,2), reachable_from(1,3), reachable_from(1,4),
%               reachable_from(1,5), reachable_from(2,3), reachable_from(2,4),
%               reachable_from(2,5), reachable_from(3,4), reachable_from(3,5),
%               reachable_from(4,5) }
%
% Origin: constructed.
% Scale:  n, the number of vertices. At every n the answer set is the pairs
%         X < Y, n(n-1)/2 of them; the one shown is that of n = 5.
% Known:  by argument and by the definition.
% Rests on: instances/transitive-closure/variant-01/01-line.lp.
%
% The case of scenario 01 of variant-01, for the encoding path by path. The
% answer sets are the same; the encoding says why.
%
% At size n the grounder works through an instance of the recursive rule for
% each X < Y < Z, n(n-1)(n-2)/6 of them.

#include "../../../domains/transitive-closure/variant-02.lp".
#include "../../../shared/graphs/line.lp".

#const n = 5.
