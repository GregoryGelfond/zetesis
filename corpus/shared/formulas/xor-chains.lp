% Two parity chains required to end apart, as clauses.
%
% The two chains of shared/chains/two-orders.lp read the same n inputs in two
% orders, and the formula says that they end in different parities. Variable I
% is input I. The parity of a chain after its first step is the input it read;
% after a later step it has a variable of its own. A step is a gate over three
% variables, the parity before it, the input read and the parity after it, and
% four clauses rule out that an odd number of the three are true. Two last
% clauses say that the ends differ. No assignment satisfies them all: both
% ends are the parity of all the inputs. The variables are 1 to 3 n - 2. The
% size is the constant n, not a multiple of 5, as in two-orders.lp; at n = 1,
% 2 and 4 the two orders are the same.
%
% Source: zetesis's scalability examples, whose formula of two parity chains
%         this is. It is written anew.
%
% Provides:
%   clause(C,L)   "clause C has the literal L." The clauses of the step K of
%                 chain H are gate(H,K,1) to gate(H,K,4), and the two last
%                 are apart(1), "an end is odd", and apart(2), "an end is
%                 even".
% It also defines reads/3, after/3 and gate/5, from which the clauses are
% made.

#const n = 7.

% reads(H,K,I): chain H reads input I at its step K.
reads(1, K, K) :- K = 1 .. n.
reads(2, K, (5*K-1)\n+1) :- K = 1 .. n.

% after(H,K,V): variable V is the parity of chain H after its step K.
after(H, 1, I) :- reads(H, 1, I).
after(1, K, n+K-1) :- K = 2 .. n.
after(2, K, 2*n+K-2) :- K = 2 .. n.

% gate(H,K,A,B,C): at step K of chain H, A is the parity before, B the input
% read and C the parity after.
gate(H, K, A, B, C) :- after(H, K-1, A), reads(H, K, B), after(H, K, C).

% Not A alone, not B alone, not C alone, and not all three.
clause(gate(H,K,1), (-A;B;C)) :- gate(H, K, A, B, C).
clause(gate(H,K,2), (A;-B;C)) :- gate(H, K, A, B, C).
clause(gate(H,K,3), (A;B;-C)) :- gate(H, K, A, B, C).
clause(gate(H,K,4), (-A;-B;-C)) :- gate(H, K, A, B, C).

% One end is odd, and one end is even.
clause(apart(1), V) :- after(_, n, V).
clause(apart(2), -V) :- after(_, n, V).
