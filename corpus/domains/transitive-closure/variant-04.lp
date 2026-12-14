% Transitive closure of chosen edges, path by path.
%
% The problem of variant-03 with the recursive rule of variant-02: a path and
% then a path. The answer sets are the same, for the reason that variant-02
% gives.
%
% This form is here to be measured, and it is not a model to follow. Its
% ground program has an instance of the recursive rule for each X, Y and Z
% with a path of edges from X to Y and from Y to Z, up to the cube of the
% vertices. Variant-01 says why the corpus has both forms.
%
% Assumed inputs: those of variant-03.

#defined edge/3.
#defined wanted/2.

% Domain encoding

% kept(X,Y): the edge from X to Y is kept.
{ kept(X,Y) : edge(X,Y,_) }.

% reachable_from(X,Y): Y is reachable from X, by one or more kept edges.
reachable_from(X, Y) :- kept(X, Y).
reachable_from(X, Z) :- reachable_from(X, Y), reachable_from(Y, Z).

% For every wanted pair, the second vertex is reachable from the first.
:- wanted(X, Y), not reachable_from(X, Y).

#show kept/2.
