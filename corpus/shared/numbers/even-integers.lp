% The first n even integers.
%
% The values 2, 4 and so on, up to 2n. The size is the constant n.
%
% Provides:
%   value(V)   "V is one of the values."

#const n = 6.

value(2*K) :- K = 1 .. n.
