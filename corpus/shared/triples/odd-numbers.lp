% Three lists of odd numbers.
%
% Each list holds the first n odd numbers. The size is the constant n.
%
% Provides:
%   first(X)    "X is in the first list."
%   second(Y)   "Y is in the second list."
%   third(Z)    "Z is in the third list."

#const n = 5.

first(2*K-1) :- K = 1 .. n.
second(2*K-1) :- K = 1 .. n.
third(2*K-1) :- K = 1 .. n.
