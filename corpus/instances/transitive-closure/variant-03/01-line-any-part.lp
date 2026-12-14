% Scenario 01: Any part of a line may be kept.
% @expect sat
% @count 16
%
% Origin: constructed.
% Scale:  n, the number of vertices. At every n there are 2^(n-1) answer
%         sets; the count is that of n = 5.
% Known:  by argument and by the definition.
%
% No pair is wanted, so every set of edges is an answer. The line has n - 1
% edges, and each is kept or not.

#include "../../../domains/transitive-closure/variant-03.lp".
#include "../../../shared/graphs/line.lp".

#const n = 5.
