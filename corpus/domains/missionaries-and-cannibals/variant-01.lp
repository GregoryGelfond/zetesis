% Missionaries and cannibals, in the action language AL.
%
% Missionaries and cannibals, as many of the one as of the other, are to cross
% a river in a boat that carries a few of them and cannot cross empty. Where
% the cannibals on a bank outnumber the missionaries there, a missionary is
% eaten. Find a sequence of crossings that brings everyone across, with no
% one eaten.
%
% The domain is a system description of AL, translated into a program the
% way Gelfond and Kahl (2014) translate one. The signature comes first; then
% the laws, each as a comment above the rule that stands for it; then the
% inertia axiom, the initial situation, the goal and the simple planning
% module. holds_at(F,T) says that fluent F holds after T crossings, and
% occurs_at(A,T) that action A is then done. A plan has at most as many
% crossings as the horizon, and none once the goal is reached.
%
% Source: the puzzle as Amarel (1968) and the planning literature state it.
%
% Assumed inputs (supplied by a separate instance file):
%   size(N)       "there are N missionaries and N cannibals."
%   capacity(K)   "the boat carries at most K people."
%   horizon(N)    "a plan has at most N crossings."
%   plan(A,T)     "the plan to verify does action A after T crossings."
%                 With no such fact a plan is found; with some, the program
%                 has an answer set when they are a plan.

#defined size/1.
#defined capacity/1.
#defined horizon/1.
#defined plan/2.

% Signature

% step(T): T crossings have been made.
step(0..N) :- horizon(N).

% group(G): G is one of the two groups.
group(missionaries; cannibals).

% number(N): N members of a group can be on a bank.
number(0..N) :- size(N).

% bank(B): B is a bank of the river.
bank(near; far).

% Statics

% opposite(B1,B2): B2 is the bank across from B1.
opposite(near, far; far, near).

% Fluents

% count(G,B,N): N members of group G are on bank B.
fluent(inertial, count(G,B,N)) :- group(G), bank(B), number(N).

% boat(B): the boat is at bank B.
fluent(inertial, boat(B)) :- bank(B).

% eaten: a missionary has been eaten. No law makes it false again.
fluent(inertial, eaten).

% Actions

% cross(M,C): M missionaries and C cannibals cross in the boat.
action(cross(M,C)) :- number(M), number(C), capacity(K), 1 <= M + C, M + C <= K.

% aboard(G,A,N): N members of group G are in the boat of action A.
aboard(missionaries, cross(M,C), M) :- action(cross(M,C)).
aboard(cannibals, cross(M,C), C) :- action(cross(M,C)).

% Laws

% cross(M,C) causes count(G,B1,N-K) if boat(B1), count(G,B1,N), where K of
% group G are aboard.
holds_at(count(G,B1,N-K), T+1) :-
    occurs_at(A, T),
    aboard(G, A, K),
    holds_at(boat(B1), T),
    holds_at(count(G,B1,N), T),
    number(N-K),
    step(T+1).

% cross(M,C) causes count(G,B2,N+K) if boat(B1), opposite(B1,B2),
% count(G,B2,N), where K of group G are aboard.
holds_at(count(G,B2,N+K), T+1) :-
    occurs_at(A, T),
    aboard(G, A, K),
    holds_at(boat(B1), T),
    opposite(B1, B2),
    holds_at(count(G,B2,N), T),
    number(N+K),
    step(T+1).

% cross(M,C) causes boat(B2) if boat(B1), opposite(B1,B2).
holds_at(boat(B2), T+1) :-
    occurs_at(A, T),
    action(A),
    holds_at(boat(B1), T),
    opposite(B1, B2),
    step(T+1).

% -count(G,B,N2) if count(G,B,N1), N1 != N2.
-holds_at(count(G,B,N2), T) :- holds_at(count(G,B,N1), T), number(N2), N1 != N2.

% -boat(B2) if boat(B1), opposite(B1,B2).
-holds_at(boat(B2), T) :- holds_at(boat(B1), T), opposite(B1, B2).

% eaten if count(missionaries,B,M), count(cannibals,B,C), 0 < M, M < C.
holds_at(eaten, T) :-
    holds_at(count(missionaries,B,M), T),
    holds_at(count(cannibals,B,C), T),
    0 < M,
    M < C.

% impossible cross(M,C) if boat(B), count(G,B,N), N < K, where K of group G
% are aboard: only those on the boat's bank board it.
-occurs_at(A, T) :-
    aboard(G, A, K),
    holds_at(boat(B), T),
    holds_at(count(G,B,N), T),
    N < K.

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

% Everyone is on the near bank with the boat, and no one has been eaten.
holds_at(count(G,near,N), 0) :- group(G), size(N).
holds_at(count(G,far,0), 0) :- group(G).
holds_at(boat(near), 0).
-holds_at(eaten, 0).

% Goal

% goal(T): after T crossings everyone is on the far bank, and no one has been
% eaten.
goal(T) :-
    size(N),
    holds_at(count(missionaries,far,N), T),
    holds_at(count(cannibals,far,N), T),
    -holds_at(eaten, T).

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
