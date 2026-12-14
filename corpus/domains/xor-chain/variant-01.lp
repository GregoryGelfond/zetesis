% The xor chain: can two chains end apart?
%
% A chain reads inputs one at a time, each of them on or off, and keeps one
% bit: whether an odd number of its steps so far read an input that is on. It
% is the chain of exclusive-or gates that computes a parity. Two chains are
% given. Switch the inputs so that one chain ends odd and the other even.
%
% Here a chain is defined step by step, as the circuit is built: the parity
% after a step is defined from the parity before it and the input read.
%
% Source: zetesis's scalability examples. The encoding is written anew.
%
% Assumed inputs (supplied by a separate instance file):
%   chain(H)       "H is a chain." There are two.
%   reads(H,K,I)   "chain H reads input I at its step K." The steps of a chain
%                  are numbered 1, 2, ... without a gap, and a step reads one
%                  input.

#defined chain/1.
#defined reads/3.

% Domain encoding

% input(I): I is an input.
input(I) :- reads(_, _, I).

% on(I): input I is on.
{ on(I) } :- input(I).

% odd(H,K): of the steps of chain H up to K, an odd number read an input that
% is on. An input that is on turns the parity, and one that is off keeps it.
% Before its first step a chain has read nothing: odd(H,0) does not hold.
odd(H, K) :- reads(H, K, I), on(I), not odd(H, K-1).
odd(H, K) :- reads(H, K, I), not on(I), odd(H, K-1).

% ends_odd(H): chain H ends odd.
ends_odd(H) :- odd(H, K), not reads(H, K+1, _).

% Of the two chains, one ends odd and the other does not.
:- chain(H), chain(G), H < G, ends_odd(H), ends_odd(G).
:- chain(H), chain(G), H < G, not ends_odd(H), not ends_odd(G).

#show on/1.
