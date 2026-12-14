% Every clause over n variables.
%
% For each way of giving a sign to every one of the n variables there is the
% clause of those n literals: 2 to the n clauses. The size is the constant n.
%
% Provides:
%   clause(C,L)   "clause C has the literal L."

#const n = 3.

clause(P, V) :- P = 0 .. 2 ** n - 1, V = 1 .. n, P / 2 ** (V-1) \ 2 = 0.
clause(P, -V) :- P = 0 .. 2 ** n - 1, V = 1 .. n, P / 2 ** (V-1) \ 2 = 1.
