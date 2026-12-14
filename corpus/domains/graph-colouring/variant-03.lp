% Graph coloring, with the fewest colors.
%
% The colorings of variant-01 that use as few colors as possible. No colors
% are given: a graph never needs more colors than it has vertices, so the
% colors are the numbers from 1 to the number of vertices.
%
% Source: a problem of the Guerin repository. The encoding is written anew.
%
% Assumed inputs: those of variant-01, without the colors.

#include "variant-01.lp".

% Domain encoding

% color(C): C is an available color. There is one for each vertex.
color(1..N) :- N = #count{ V : vertex(V) }.

% used(C): some vertex has color C.
used(C) :- colored(_, C).

% Solver directives

% The fewer colors the better.
#minimize{ 1, C : used(C) }.
