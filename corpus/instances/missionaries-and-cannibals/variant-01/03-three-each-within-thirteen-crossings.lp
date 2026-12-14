% Instance 03: Three of each and a boat for two, at most thirteen crossings.
% @expect sat
% @count 60
%
% The four plans of eleven crossings, and the plans of thirteen, which make
% one crossing that they then undo. The count is clingo's.

#include "../../../domains/missionaries-and-cannibals/variant-01.lp".

size(3).

capacity(2).

#const crossings = 13.

horizon(crossings).
