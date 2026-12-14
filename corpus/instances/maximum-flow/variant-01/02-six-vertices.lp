% Scenario 02: A network of six vertices.
% @expect sat
% @cost { -16 }
% @count optimal 6
%
% Origin: written.
% Scale:  fixed, at 6 vertices and 8 edges.
% Known:  by clingo alone.
%
% Everything that reaches the sink passes along the edge from a to c or the
% edge from b to d, which carry 7 and 9: no flow exceeds 16. clingo finds six
% flows that reach it.

#include "../../../domains/maximum-flow/variant-01.lp".

vertex(s; a; b; c; d; t).

source(s).
sink(t).

edge(s, a, 10; s, b, 8).
edge(a, b, 5; a, c, 7).
edge(b, d, 9).
edge(d, c, 6; d, t, 7).
edge(c, t, 10).
