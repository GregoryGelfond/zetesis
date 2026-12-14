% Scenario 01: Any part of a line may be kept.
% @expect sat
% @count 16
%
% Origin: constructed.
% Scale:  n, the number of vertices. At every n there are 2^(n-1) answer
%         sets; the count is that of n = 5.
% Known:  by argument and by the definition.
% Rests on: instances/transitive-closure/variant-03/01-line-any-part.lp.
%
% The case of scenario 01 of variant-03, for the encoding path by path. The
% answer sets are the same; the encoding says why.

#include "../../../domains/transitive-closure/variant-04.lp".
#include "../../../shared/graphs/line.lp".

#const n = 5.
