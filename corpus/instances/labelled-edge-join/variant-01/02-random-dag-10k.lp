% Instance 02: The edges of the random graph of 10000 edges whose ends differ
% in label by more than half the number of vertices.
% @expect sat
% @count 1
%
% The one answer set shows 1877 atoms, too many to list here.

#include "../../../domains/labelled-edge-join/variant-01.lp".
#include "../../../shared/graphs/random-dag-10k.lp".
#include "../../../shared/graphs/random-dag-10k-labels.lp".

#const gap = 4545.
