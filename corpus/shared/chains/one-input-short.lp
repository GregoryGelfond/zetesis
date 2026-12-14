% Two chains, one of them an input short.
%
% Both chains read the inputs in order. The first reads all n of them, and the
% second stops before the last. The size is the constant n.
%
% Provides:
%   chain(H)       "H is a chain."
%   reads(H,K,I)   "chain H reads input I at its step K."

#const n = 5.

chain(1; 2).

reads(1, K, K) :- K = 1 .. n.
reads(2, K, K) :- K = 1 .. n - 1.
