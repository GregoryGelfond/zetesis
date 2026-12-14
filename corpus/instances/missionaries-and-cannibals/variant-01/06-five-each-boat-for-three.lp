% Instance 06: Five of each and a boat for three, at most eleven crossings.
% @expect sat
% @count 25
%
% Five of each still cross with a boat for three, in eleven crossings at the
% least. The count is clingo's.

#include "../../../domains/missionaries-and-cannibals/variant-01.lp".

size(5).

capacity(3).

#const crossings = 11.

horizon(crossings).
