% Ramsey graphs.
%
% Color every pair of the given vertices red or blue so that no three vertices
% are joined in one color. With enough vertices this cannot be done.
%
% Source: a problem of the Guerin repository. The encoding is written anew.
%
% Assumed inputs (supplied by a separate instance file):
%   vertex(V)   "V is a vertex."

#defined vertex/1.

% Domain encoding

% red(X,Y), blue(X,Y): the pair of X and Y, X the lesser, has that color.
1 { red(X,Y); blue(X,Y) } 1 :- vertex(X), vertex(Y), X < Y.

% No three vertices are joined in red, and none in blue.
:- red(X, Y), red(Y, Z), red(X, Z).
:- blue(X, Y), blue(Y, Z), blue(X, Z).

#show red/2.
