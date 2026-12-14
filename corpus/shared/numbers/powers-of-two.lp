% The first n powers of two.
%
% The values 1, 2, 4 and so on, up to 2 to the power n - 1. The size is the
% constant n.
%
% Provides:
%   value(V)   "V is one of the values."

#const n = 6.

value(2**K) :- K = 0 .. n - 1.
