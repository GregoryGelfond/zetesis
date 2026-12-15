% Scenario 06: No labelling of the complete graph on five vertices.
% @expect unsat
%
% Origin: constructed.
% Scale:  n, the number of vertices. The expectation holds from n = 5 on.
% Known:  by a known result (Golomb, 1972), and by clingo at n = 5.
%
% A graceful labelling of a complete graph is a perfect ruler: marks whose
% distances are each number up to its length exactly once. None has more than
% four marks.

#include "../../../domains/graceful-graphs/variant-01.lp".
#include "../../../shared/graphs/complete.lp".

#const n = 5.
