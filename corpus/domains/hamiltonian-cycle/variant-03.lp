% Hamiltonian cycle, each cycle once.
%
% The tours of variant-01, one for each cycle. A cycle is toured in two
% directions, so an axiom keeps one: the tour leaves the start for the lesser
% of the start's two neighbors on the cycle.
%
% Assumed inputs: those of variant-01. The order of the vertices' names is
% used.

#include "variant-01.lp".

% Symmetry breaking

% The vertex after the start is less than the vertex before it.
:- start(S), next(S, X), next(Y, S), Y < X.
