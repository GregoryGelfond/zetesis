% I am my own grandpa.
% @expect sat
% @count 1
% @query yes { grandfather_of(X, me) } = { me }
%
% Origin: written.
% Scale:  fixed, at 6 persons.
% Known:  by the definition.
% Source: a problem of the Guerin repository, after the song "I'm My Own
%         Grandpa". The encoding is written anew.
%
% I married a widow who had a grown daughter, and my father married the
% daughter. A parent's spouse counts as a parent. So the daughter, my father's
% wife, is my mother, and I, her mother's husband, am her father: I am my own
% grandfather.

% male(X): X is a man or a boy. The widow and her daughter are not.
male(me; father; baby; brother).

% child_of(C,P): C was born to P. The baby is mine and the widow's; my brother
% is my father's and the daughter's.
child_of(me, father).
child_of(daughter, widow).
child_of(baby, me; baby, widow).
child_of(brother, father; brother, daughter).

% married(X,Y): X and Y are married, given once.
married(me, widow; father, daughter).

% married_to(X,Y): X is married to Y, read in either direction.
married_to(X, Y) :- married(X, Y).
married_to(Y, X) :- married(X, Y).

% parent_of(P,C): P is a parent of C, by birth or by marriage to a parent by
% birth.
parent_of(P, C) :- child_of(C, P).
parent_of(S, C) :- married_to(S, P), child_of(C, P).

% grandfather_of(G,C): G is male and a parent of a parent of C.
grandfather_of(G, C) :- male(G), parent_of(G, P), parent_of(P, C).

#show grandfather_of/2.
