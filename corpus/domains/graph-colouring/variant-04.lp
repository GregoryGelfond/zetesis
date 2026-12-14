% Graph coloring, with the fewest colors, each coloring once.
%
% The colorings of variant-03, each found once. The colors differ only in
% their names, so an axiom fixes which class of vertices gets which color, as
% in variant-02: the colors are taken in order, by the least vertex of each.
%
% Source: a problem of the Guerin repository. The encoding is written anew.
%
% Assumed inputs: those of variant-03. The order of the vertices' names is
% used.

#include "variant-03.lp".

% Symmetry breaking

% A vertex takes a color after the first only if a lesser vertex takes the
% color before it.
:- colored(V, C+1), color(C), not colored(U, C) : vertex(U), U < V.
