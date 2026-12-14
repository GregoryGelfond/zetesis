% A formula with two kinds of variables.
%
% Two play on a set of clauses. The chooser gives values to its variables
% first. The opponent then gives values to the others, and wins when every
% clause holds. Find values for the chooser's variables that leave the
% opponent no way to win. It is a quantified Boolean formula with an "exists"
% and then a "for all".
%
% The opponent's values are not chosen but set by a disjunction, each variable
% true or false. When a clause fails, the opponent is beaten, and then every
% one of its variables is given both values. An answer set must be beaten,
% and no part of it may satisfy its reduct: the rules above the last one,
% which is read against the answer set and is gone once that is beaten.
% Values with which the opponent wins would be such a part. So an answer set
% stands for all of the opponent's values at once, and it exists exactly when
% none wins.
%
% Source: zetesis's scalability examples; the method, saturation, is the
% standard one. The encoding is written anew.
%
% Assumed inputs (supplied by a separate instance file):
%   clause(C,L)   "clause C has the literal L." A literal is a positive
%                 integer, for a variable, or a negative one, for its negation;
%                 it is never 0.
%   chooser(V)    "variable V is the chooser's." The other variables are the
%                 opponent's. A variable of the chooser that occurs in no
%                 clause still takes a value, and each value is an answer of
%                 its own.

#defined clause/2.
#defined chooser/1.

% Domain encoding

% variable(V): V occurs in the formula. opposed(V): V is the opponent's.
variable(|L|) :- clause(_, L).
opposed(V) :- variable(V), not chooser(V).

% value(B): B is a truth value.
value(true; false).

% chosen(V,B): the chooser gives its variable V the value B.
1 { chosen(V,B) : value(B) } 1 :- chooser(V).

% answered(V,B): the opponent gives its variable V the value B.
answered(V, B) : value(B) :- opposed(V).

% has(V,B): variable V has the value B.
has(V, B) :- chosen(V, B).
has(V, B) :- answered(V, B).

% fails(C,L): the literal L of clause C does not hold.
fails(C, L) :- clause(C, L), L > 0, has(L, false).
fails(C, L) :- clause(C, L), L < 0, has(-L, true).

% beaten: some clause has no literal that holds.
beaten :- clause(C, _), fails(C, L) : clause(C, L).

% Once beaten, each of the opponent's variables has both values.
answered(V, B) :- opposed(V), value(B), beaten.

% The opponent is beaten.
:- not beaten.

#show chosen/2.
