% Subset sum.
%
% Choose some of the given values so that they sum to the target.
%
% Source: a problem of the Guerin repository. The encoding is written anew.
%
% Assumed inputs (supplied by a separate instance file):
%   value(V)    "V is one of the values." The values are distinct integers.
%   target(T)   "the chosen values are to sum to T."

#defined value/1.
#defined target/1.

% Domain encoding

% chosen(V): value V is chosen.
{ chosen(V) } :- value(V).

% The chosen values sum to the target.
:- target(T), #sum{ V : chosen(V) } != T.

#show chosen/1.
