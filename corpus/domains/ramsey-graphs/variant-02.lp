% Ramsey graphs, three and four.
%
% Color every pair of the given vertices red or blue so that no three vertices
% are joined in red and no four in blue. Where variant-01 forbids a triangle in
% either color, this variant lets blue have triangles.
%
% Source: a problem of the Guerin repository. The encoding is written anew.
%
% Assumed inputs (supplied by a separate instance file):
%   vertex(V)   "V is a vertex."

#defined vertex/1.

% Domain encoding

% red(X,Y), blue(X,Y): the pair of X and Y, X the lesser, has that color.
1 { red(X,Y); blue(X,Y) } 1 :- vertex(X), vertex(Y), X < Y.

% No three vertices are joined in red, and no four in blue.
:- red(X, Y), red(Y, Z), red(X, Z).
:- blue(W, X), blue(W, Y), blue(W, Z), blue(X, Y), blue(X, Z), blue(Y, Z).

#show red/2.
