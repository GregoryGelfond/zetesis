% Bin packing, the fewest bins, each packing once.
%
% The packings of variant-02, each found once, by the axiom of variant-03: the
% bins are numbered in the order of their least items.
%
% Source: a problem of the Guerin repository. The encoding is written anew.
%
% Assumed inputs: those of variant-02. The order of the items' names is used.

#include "variant-02.lp".

% Symmetry breaking

% An item is in a bin after the first only if a lesser item is in the bin
% before it.
:- in(I, B), B > 1, not in(J, B-1) : item(J), J < I.
