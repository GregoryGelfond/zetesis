% Two chains over the same inputs, in two orders.
%
% The first chain reads the inputs 1 to n in order. The second goes round the
% ring of them five at a time: it reads input 5, then 10, and so on, counting
% on past n to 1. The size is the constant n, which must not be a multiple of
% 5: the second chain then reads every input once, the last of them input n.
% At n = 1, 2 and 4 the two orders are the same.
%
% Provides:
%   chain(H)       "H is a chain."
%   reads(H,K,I)   "chain H reads input I at its step K."

#const n = 7.

chain(1; 2).

reads(1, K, K) :- K = 1 .. n.
reads(2, K, (5*K-1)\n+1) :- K = 1 .. n.
