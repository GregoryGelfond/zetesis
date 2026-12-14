% The bridge and the torch, in the action language AL.
%
% Some people must cross a narrow bridge at night with one torch. At most two
% cross at a time, they must carry the torch, and a group walks at the pace of
% its slower member. The plan sought brings everyone across in the least total
% time.
%
% The puzzle is written as a system description of AL, translated into a
% program the way Gelfond and Kahl (2014) translate one. The signature comes
% first; then the laws, each as a comment above the rule that stands for it;
% then the inertia axiom, the initial situation, the goal and the simple
% planning module, with the total time as the objective. holds_at(F,T) says
% that fluent F holds after T crossings, and occurs_at(A,T) that action A is
% then done. The planning module asks for at most the horizon's number of
% crossings, and for none once the goal is reached.
%
% Assumed inputs (supplied by a separate instance file):
%   person(P)            "P is one of the people."
%   crossing_time(P,N)   "P needs N units of time to cross alone."
%   horizon(N)           "a plan has at most N crossings."
%   plan(A,T)            "the plan to verify does action A after T crossings."
%                        With no such fact a plan is found; with some, the
%                        program has an answer set when they are a plan.

#defined person/1.
#defined crossing_time/2.
#defined horizon/1.
#defined plan/2.

% Signature

% step(T): T crossings have been made.
step(0..N) :- horizon(N).

% side(S): S is an end of the bridge.
side(near; far).

% Statics

% opposite(S1,S2): S2 is the end across from S1.
opposite(near, far; far, near).

% Fluents

% at(P,S): person P is at end S.
fluent(inertial, at(P,S)) :- person(P), side(S).

% torch(S): the torch is at end S.
fluent(inertial, torch(S)) :- side(S).

% Actions

% cross(P,Q): P and Q cross together with the torch; cross(P,P): P crosses
% alone with it. A pair is written once, in the order of its two names.
action(cross(P,Q)) :- person(P), person(Q), P <= Q.

% member(P,A): person P is in the group of action A.
member(P, cross(P,Q)) :- action(cross(P,Q)).
member(Q, cross(P,Q)) :- action(cross(P,Q)).

% duration(A,N): action A takes N units of time, the time of its slower
% member.
duration(A, N) :-
    action(A),
    N = #max{ M : member(P,A), crossing_time(P,M) }.

% Laws

% cross(P,Q) causes at(X,S2) if torch(S1), opposite(S1,S2), for each member
% X of the group.
holds_at(at(X,S2), T+1) :-
    occurs_at(A, T),
    member(X, A),
    holds_at(torch(S1), T),
    opposite(S1, S2),
    step(T+1).

% cross(P,Q) causes torch(S2) if torch(S1), opposite(S1,S2).
holds_at(torch(S2), T+1) :-
    occurs_at(A, T),
    action(A),
    holds_at(torch(S1), T),
    opposite(S1, S2),
    step(T+1).

% -at(P,S2) if at(P,S1), opposite(S1,S2).
-holds_at(at(P,S2), T) :- holds_at(at(P,S1), T), opposite(S1, S2).

% -torch(S2) if torch(S1), opposite(S1,S2).
-holds_at(torch(S2), T) :- holds_at(torch(S1), T), opposite(S1, S2).

% impossible cross(P,Q) if at(X,S1), torch(S2), opposite(S1,S2), for a member
% X of the group: nobody crosses without the torch.
-occurs_at(A, T) :-
    member(X, A),
    holds_at(at(X,S1), T),
    holds_at(torch(S2), T),
    opposite(S1, S2).

% impossible A1, A2, for two different actions: there is one torch, so one
% group crosses at a time.
-occurs_at(A1, T) | -occurs_at(A2, T) :- action(A1), action(A2), A1 < A2, step(T).

% Inertia axiom

% An inertial fluent keeps its value unless it is caused to take the other.
holds_at(F, T+1) :- fluent(inertial, F), holds_at(F, T), not -holds_at(F, T+1), step(T+1).
-holds_at(F, T+1) :- fluent(inertial, F), -holds_at(F, T), not holds_at(F, T+1), step(T+1).

% Closed world assumption for actions

% An action that is not known to occur does not occur.
-occurs_at(A, T) :- action(A), step(T), not occurs_at(A, T).

% Initial situation

% Everyone is at the near end, and so is the torch.
holds_at(at(P,near), 0) :- person(P).
holds_at(torch(near), 0).

% Goal

% goal(T): after T crossings everyone is at the far end.
goal(T) :-
    step(T),
    holds_at(at(P,far), T) : person(P).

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

% Solver directives

% Minimize the total time of the crossings.
#minimize{ N,T : occurs_at(A,T), duration(A,N) }.

#show occurs_at/2.
