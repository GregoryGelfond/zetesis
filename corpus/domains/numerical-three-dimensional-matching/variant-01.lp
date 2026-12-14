% Numerical three-dimensional matching.
%
% Three lists of numbers of the same length are given. Form triples, a number
% from each list, so that every number is in exactly one triple and every
% triple sums to the target.
%
% Source: a problem of the Guerin repository. The encoding is written anew.
%
% Assumed inputs (supplied by a separate instance file):
%   first(X)    "X is in the first list."
%   second(Y)   "Y is in the second list."
%   third(Z)    "Z is in the third list." The numbers of a list are distinct.
%   target(B)   "every triple is to sum to B."

#defined first/1.
#defined second/1.
#defined third/1.
#defined target/1.

% Domain encoding

% triple(X,Y,Z): X, Y and Z form a triple. Only triples that sum to the target
% are formed, and every number of each list is in exactly one.
1 { triple(X,Y,Z) : second(Y), third(Z), X+Y+Z = B } 1 :- first(X), target(B).
1 { triple(X,Y,Z) : first(X), third(Z), X+Y+Z = B } 1 :- second(Y), target(B).
1 { triple(X,Y,Z) : first(X), second(Y), X+Y+Z = B } 1 :- third(Z), target(B).

#show triple/3.
