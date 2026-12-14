% The xor chain, by counting.
%
% The problem of variant-01 with the end of a chain stated outright: a chain
% ends odd when an odd number of its steps read an input that is on. The order
% in which it reads them does not enter.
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

% reads_on(H,N): N of the steps of chain H read an input that is on.
reads_on(H, N) :- chain(H), N = #count{ K : reads(H,K,I), on(I) }.

% ends_odd(H): chain H ends odd.
ends_odd(H) :- reads_on(H, N), N \ 2 = 1.

% Of the two chains, one ends odd and the other does not.
:- chain(H), chain(G), H < G, ends_odd(H), ends_odd(G).
:- chain(H), chain(G), H < G, not ends_odd(H), not ends_odd(G).

#show on/1.
