% Satisfiability.
%
% Give every variable of a formula a truth value so that every clause holds. A
% clause is a set of literals, and it holds when one of them does.
%
% Source: a problem of the Guerin repository. The encoding is written anew.
%
% Assumed inputs (supplied by a separate instance file):
%   clause(C,L)   "clause C has the literal L." A literal is a positive
%                 integer, for a variable, or a negative one, for its negation.

#defined clause/2.

% Domain encoding

% variable(V): V occurs in the formula, as itself or negated.
variable(|L|) :- clause(_, L).

% true(V): variable V is true. A variable that is not true is false.
{ true(V) } :- variable(V).

% satisfied(C): clause C has a literal that holds.
satisfied(C) :- clause(C, L), L > 0, true(L).
satisfied(C) :- clause(C, L), L < 0, not true(-L).

% Every clause is satisfied.
:- clause(C, _), not satisfied(C).

#show true/1.
