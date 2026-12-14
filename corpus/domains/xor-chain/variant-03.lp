% The xor chain, by clauses.
%
% The problem of variant-01 as a formula. The parity after a step is not
% defined but chosen, and held to its gate by constraints, one for each way in
% which the parity before the step, the input read and the parity after it
% can disagree.
%
% Source: zetesis's scalability examples. The encoding is written anew.
%
% Assumed inputs: those of variant-01.

#defined chain/1.
#defined reads/3.

% Domain encoding

% input(I): I is an input.
input(I) :- reads(_, _, I).

% on(I): input I is on.
{ on(I) } :- input(I).

% odd(H,K): of the steps of chain H up to K, an odd number read an input that
% is on. It is chosen here, and the constraints below hold it to that meaning.
% Before its first step a chain has read nothing: odd(H,0) does not hold.
{ odd(H,K) } :- reads(H, K, _).

% At a step, of the parity before it, the input read and the parity after it,
% an even number hold.
:- reads(H, K, I), odd(H, K), not odd(H, K-1), not on(I).
:- reads(H, K, I), not odd(H, K), odd(H, K-1), not on(I).
:- reads(H, K, I), not odd(H, K), not odd(H, K-1), on(I).
:- reads(H, K, I), odd(H, K), odd(H, K-1), on(I).

% ends_odd(H): chain H ends odd.
ends_odd(H) :- odd(H, K), not reads(H, K+1, _).

% Of the two chains, one ends odd and the other does not.
:- chain(H), chain(G), H < G, ends_odd(H), ends_odd(G).
:- chain(H), chain(G), H < G, not ends_odd(H), not ends_odd(G).

#show on/1.
