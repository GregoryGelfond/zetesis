% Hamiltonian path, the cheapest.
%
% The paths of variant-01, where every edge has a cost: find a path whose
% edges cost the least in total.
%
% Source: a problem of the Guerin repository. The encoding is written anew.
%
% Assumed inputs: those of variant-01, and
%   cost(X,Y,C)   "the edge that joins X and Y costs C." Each cost is given
%                 once, in either direction.

#include "variant-01.lp".

#defined cost/3.

% Solver directives

% The cheaper the path the better. A step from X to Y costs what the edge
% between them costs, in whichever direction that cost is given.
#minimize{ C, X, Y : next(X,Y), cost(X,Y,C); C, X, Y : next(X,Y), cost(Y,X,C) }.
