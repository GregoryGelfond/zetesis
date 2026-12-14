% Graph coloring, each coloring once.
%
% The colorings of variant-01, each found once. The colors differ only in their
% names, so an axiom fixes which class of vertices gets which color: the colors
% are taken in order, by the least vertex of each.
%
% Source: a problem of the Guerin repository. The encoding is written anew.
%
% Assumed inputs: those of variant-01. The order of the colors' names and of
% the vertices' names is used.

#include "variant-01.lp".

% Symmetry breaking

% follows(C,D): among the colors, D is the next after C.
follows(C, D) :- color(C), color(D), C < D, #count{ E : color(E), C < E, E < D } = 0.

% A vertex takes a color after the first only if a lesser vertex takes the
% color before it.
:- colored(V, D), follows(C, D), not colored(U, C) : vertex(U), U < V.
