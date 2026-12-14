% Instance 05: Four of each and a boat for three, at most nine crossings.
% @expect sat
% @count 32
%
% A boat for three brings four of each across, in nine crossings at the least.
% The count is clingo's.

#include "../../../domains/missionaries-and-cannibals/variant-01.lp".

size(4).

capacity(3).

#const crossings = 9.

horizon(crossings).
