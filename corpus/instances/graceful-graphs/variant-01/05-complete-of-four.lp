% Scenario 05: The labellings of the complete graph on four vertices.
% @expect sat
% @count 48
%
% Origin: constructed.
% Scale:  fixed. The complete graph on n vertices has a graceful labelling
%         only up to n = 4.
% Known:  by clingo alone.
%
% The six differences are those of a perfect ruler with four marks: the numbers
% are 0, 1, 4, 6 or 0, 2, 5, 6, each placed in 24 ways.

#include "../../../domains/graceful-graphs/variant-01.lp".
#include "../../../shared/graphs/complete.lp".

#const n = 4.
