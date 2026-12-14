% Equal sum partition.
%
% Split the given values into two parts that have the same sum. The parts have
% names, a and b, so each split is found twice.
%
% Source: a problem of the Guerin repository. The encoding is written anew.
%
% Assumed inputs (supplied by a separate instance file):
%   value(V)   "V is one of the values." The values are distinct integers.

#defined value/1.

% Domain encoding

% in(V,P): value V is in part P. Every value is in one of the two parts.
1 { in(V,a); in(V,b) } 1 :- value(V).

% The two parts have the same sum. Each term carries its value, so a value in
% one part and its negative in the other are both counted.
:- #sum{ V, V : in(V,a); -V, V : in(V,b) } != 0.

#show in/2.
