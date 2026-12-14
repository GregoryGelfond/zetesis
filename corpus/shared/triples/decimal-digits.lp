% Three lists whose matching can be read off the decimal digits.
%
% The first list holds 1 to n, the second the tens from 10 to 10n, and the
% third the numbers 11k + 1 for k from 0 to n - 1. The size is the constant n,
% which is at most 9.
%
% Provides:
%   first(X)    "X is in the first list."
%   second(Y)   "Y is in the second list."
%   third(Z)    "Z is in the third list."

#const n = 5.

first(1..n).
second(10*K) :- K = 1 .. n.
third(11*K+1) :- K = 0 .. n - 1.
