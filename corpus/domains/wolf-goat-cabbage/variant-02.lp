% The wolf, the goat and the cabbage, in the action language AL.
%
% The puzzle of variant-01 as a system description of AL, translated into a
% program the way Gelfond and Kahl (2014) translate one. The signature comes
% first; then the laws, each as a comment above the rule that stands for it;
% then the inertia axiom, the initial situation, the goal and the simple
% planning module. holds_at(F,T) says that fluent F holds after T crossings,
% and occurs_at(A,T) that action A is then done. Where variant-01 asks for a
% given number of crossings, the planning module asks for at most that many,
% and for none once the goal is reached.
%
% Source: a problem of the Guerin repository, and an exercise of the book.
%         The encoding is written anew.
%
% Assumed inputs (supplied by a separate instance file):
%   horizon(N)   "a plan has at most N crossings."

#defined horizon/1.

% Signature

% step(T): T crossings have been made.
step(0..N) :- horizon(N).

% item(I): I is one of the three the farmer brings across.
item(wolf; goat; cabbage).

% object(O): O is the farmer or an item.
object(farmer).
object(I) :- item(I).

% bank(B): B is a bank of the river.
bank(near; far).

% Statics

% opposite(B1,B2): B2 is the bank across from B1.
opposite(near, far; far, near).

% eats(X,Y): X eats Y when the farmer is not there.
eats(wolf, goat; goat, cabbage).

% Fluents

% at(O,B): object O is on bank B.
fluent(inertial, at(O,B)) :- object(O), bank(B).

% eaten(Y): Y has been eaten. No law makes it false again.
fluent(inertial, eaten(Y)) :- eats(_, Y).

% Actions

% cross: the farmer crosses alone. ferry(I): he crosses with item I.
action(cross).
action(ferry(I)) :- item(I).

% Laws

% cross causes at(farmer,B2) if at(farmer,B1), opposite(B1,B2).
holds_at(at(farmer,B2), T+1) :-
    occurs_at(cross, T),
    holds_at(at(farmer,B1), T),
    opposite(B1, B2),
    step(T+1).

% ferry(I) causes at(farmer,B2) if at(farmer,B1), opposite(B1,B2).
holds_at(at(farmer,B2), T+1) :-
    occurs_at(ferry(_), T),
    holds_at(at(farmer,B1), T),
    opposite(B1, B2),
    step(T+1).

% ferry(I) causes at(I,B2) if at(I,B1), opposite(B1,B2).
holds_at(at(I,B2), T+1) :-
    occurs_at(ferry(I), T),
    holds_at(at(I,B1), T),
    opposite(B1, B2),
    step(T+1).

% -at(O,B2) if at(O,B1), opposite(B1,B2).
-holds_at(at(O,B2), T) :- holds_at(at(O,B1), T), opposite(B1, B2).

% eaten(Y) if eats(X,Y), at(X,B), at(Y,B), -at(farmer,B).
holds_at(eaten(Y), T) :-
    eats(X, Y),
    holds_at(at(X,B), T),
    holds_at(at(Y,B), T),
    -holds_at(at(farmer,B), T).

% impossible ferry(I) if at(farmer,B1), at(I,B2), opposite(B1,B2).
-occurs_at(ferry(I), T) :-
    item(I),
    holds_at(at(farmer,B1), T),
    holds_at(at(I,B2), T),
    opposite(B1, B2).

% impossible A1, A2, for two different actions: the one boat crosses once at
% a time.
-occurs_at(A1, T) | -occurs_at(A2, T) :- action(A1), action(A2), A1 < A2, step(T).

% Inertia axiom

% An inertial fluent keeps its value unless it is caused to take the other.
holds_at(F, T+1) :- fluent(inertial, F), holds_at(F, T), not -holds_at(F, T+1), step(T+1).
-holds_at(F, T+1) :- fluent(inertial, F), -holds_at(F, T), not holds_at(F, T+1), step(T+1).

% Closed world assumption for actions

% An action that is not known to occur does not occur.
-occurs_at(A, T) :- action(A), step(T), not occurs_at(A, T).

% Initial situation

% Everything is on the near bank, and nothing has been eaten.
holds_at(at(O,near), 0) :- object(O).
-holds_at(eaten(Y), 0) :- eats(_, Y).

% Goal

% goal(T): after T crossings the three are on the far bank, and neither the
% goat nor the cabbage has been eaten.
goal(T) :-
    holds_at(at(wolf,far), T),
    holds_at(at(goat,far), T),
    holds_at(at(cabbage,far), T),
    -holds_at(eaten(goat), T),
    -holds_at(eaten(cabbage), T).

% Planning module

% The goal is reached within the horizon.
success :- goal(T), step(T).
:- not success.

% One action occurs at every step until the goal is reached.
1 { occurs_at(A,T) : action(A) } 1 :- step(T), not goal(T), step(T+1).

#show occurs_at/2.
