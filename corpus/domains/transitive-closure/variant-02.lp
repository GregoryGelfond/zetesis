% Transitive closure, path by path.
%
% The problem of variant-01 with the recursive rule in its other common form:
% a path and then a path, where variant-01 has an edge and then a path. The
% answer sets are the same: a path is an edge, or an edge and then a path, and
% two paths end to end are a path.
%
% This form is here to be measured, and it is not a model to follow. Its
% recursive rule has an instance for each X, Y and Z with a path from X to Y
% and a path from Y to Z, up to the cube of the vertices, where the rule of
% variant-01 has at most edges times vertices. Variant-01 says why the corpus
% has both forms.
%
% Assumed inputs: those of variant-01.

#defined edge/3.

% Domain encoding

% reachable_from(X,Y): Y is reachable from X, by one or more edges.
reachable_from(X, Y) :- edge(X, Y, _).
reachable_from(X, Z) :- reachable_from(X, Y), reachable_from(Y, Z).

#show reachable_from/2.
