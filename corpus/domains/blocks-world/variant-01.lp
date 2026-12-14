% The blocks world, in the action language AL.
%
% Blocks stand on a table, in towers. One block is moved at a time: a block
% with nothing on it, onto the table or onto another block with nothing on
% it. Find a sequence of moves that turns the given towers into towers with
% the given blocks on one another.
%
% The domain is a system description of AL, translated into a program the
% way Gelfond and Kahl (2014) translate one. The signature comes first; then
% the laws, each as a comment above the rule that stands for it; then the
% inertia axiom, the initial situation, the goal and the simple planning
% module. holds_at(F,T) says that fluent F holds after T moves, and
% occurs_at(A,T) that action A is then done. A plan has at most as many moves
% as the horizon, and none once the goal is reached.
%
% Source: the blocks world of the planning literature, and of the book.
%
% Assumed inputs (supplied by a separate instance file):
%   block(B)          "B is a block."
%   initially(F)      "fluent F holds at the start." Every block is on one
%                     location.
%   finally(F)        "fluent F holds at the end."
%   horizon(N)        "a plan has at most N moves."
%   plan(A,T)         "the plan to verify does action A after T moves."
%                     With no such fact a plan is found; with some, the
%                     program has an answer set when they are a plan.

#defined block/1.
#defined initially/1.
#defined finally/1.
#defined horizon/1.
#defined plan/2.

% Signature

% step(T): T moves have been made.
step(0..N) :- horizon(N).

% location(L): L is the table or a block.
location(table).
location(B) :- block(B).

% Fluents

% on(B,L): block B is on location L.
fluent(inertial, on(B,L)) :- block(B), location(L), B != L.

% Actions

% move(B,L): block B is moved onto location L.
action(move(B,L)) :- block(B), location(L), B != L.

% Laws

% move(B,L) causes on(B,L).
holds_at(on(B,L), T+1) :- occurs_at(move(B,L), T), step(T+1).

% -on(B,L2) if on(B,L1), L1 != L2.
-holds_at(on(B,L2), T) :-
    holds_at(on(B,L1), T),
    location(L2),
    B != L2,
    L1 != L2.

% impossible move(B,L) if on(B1,B): a block under another is not moved.
-occurs_at(move(B,L), T) :- action(move(B,L)), holds_at(on(_,B), T).

% impossible move(B,B2) if on(B1,B2): a block goes only onto a block with
% nothing on it.
-occurs_at(move(B,B2), T) :- action(move(B,B2)), block(B2), holds_at(on(_,B2), T).

% impossible move(B,L) if on(B,L): a move changes where the block is.
-occurs_at(move(B,L), T) :- holds_at(on(B,L), T).

% impossible A1, A2, for two different actions: one block is moved at a time.
-occurs_at(A1, T) | -occurs_at(A2, T) :- action(A1), action(A2), A1 < A2, step(T).

% Inertia axiom

% An inertial fluent keeps its value unless it is caused to take the other.
holds_at(F, T+1) :- fluent(inertial, F), holds_at(F, T), not -holds_at(F, T+1), step(T+1).
-holds_at(F, T+1) :- fluent(inertial, F), -holds_at(F, T), not holds_at(F, T+1), step(T+1).

% Closed world assumption for actions

% An action that is not known to occur does not occur.
-occurs_at(A, T) :- action(A), step(T), not occurs_at(A, T).

% Initial situation

% The fluents given hold at the start.
holds_at(F, 0) :- initially(F).

% Goal

% unmet(T): after T moves a fluent of the goal does not hold.
unmet(T) :- finally(F), step(T), not holds_at(F, T).

% goal(T): after T moves every fluent of the goal holds.
goal(T) :- step(T), not unmet(T).

% Planning module

% The goal is reached within the horizon.
success :- goal(T), step(T).
:- not success.

% One action occurs at every step until the goal is reached, when no plan is
% given.
1 { occurs_at(A,T) : action(A) } 1 :- step(T), not goal(T), step(T+1), not given.

% Plan verification

% given: the instance states a plan to verify.
given :- plan(_, _).

% The actions of a given plan occur, and no others.
occurs_at(A, T) :- plan(A, T).

% acted(T): the given plan has an action after T steps.
acted(T) :- plan(_, T).

% A given plan names actions of the domain, at steps before the horizon.
:- plan(A, _), not action(A).
:- plan(_, T), not step(T).
:- plan(_, T), not step(T+1).

% A given plan has an action at every step until the goal is reached, and
% none after.
:- given, step(T), step(T+1), not goal(T), not acted(T).
:- plan(_, T), goal(T).

#show occurs_at/2.
