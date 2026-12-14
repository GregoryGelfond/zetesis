% Equal sum partition, each split once.
%
% The splits of variant-01, each found once. The two parts differ only in their
% names, so an axiom fixes which is which: the least value is in part a.
%
% Source: a problem of the Guerin repository. The encoding is written anew.
%
% Assumed inputs: those of variant-01.

#include "variant-01.lp".

% Symmetry breaking

% The least value is in part a.
:- in(V, b), V = #min{ W : value(W) }.
