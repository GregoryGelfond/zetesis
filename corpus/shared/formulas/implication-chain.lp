% A chain of implications.
%
% The first variable holds, and each variable implies the next: the clause 1,
% and the clauses "not i, or i + 1" for i from 1 to n - 1. The size is the
% constant n.
%
% Provides:
%   clause(C,L)   "clause C has the literal L."

#const n = 6.

clause(0, 1).
clause(I, -I) :- I = 1 .. n - 1.
clause(I, I+1) :- I = 1 .. n - 1.
