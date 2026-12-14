% The wolf, the goat and the cabbage.
%
% A farmer has to bring a wolf, a goat and a cabbage across a river. The boat
% holds him and one of the three. Left without him on a bank, the wolf eats the
% goat and the goat eats the cabbage. Find a way across in a given number of
% crossings.
%
% Source: a problem of the Guerin repository. The encoding is written anew.
%
% Assumed inputs (supplied by a separate instance file):
%   horizon(N)   "the farmer crosses N times."

#defined horizon/1.

% Domain encoding

% item(I): I is one of the three the farmer brings across.
item(wolf; goat; cabbage).

% eats(X,Y): X eats Y when the farmer is not there.
eats(wolf, goat; goat, cabbage).

% other(B1,B2): B2 is the bank across from B1.
other(near, far; far, near).

% at(X,B,T): X, the farmer or an item, is on bank B after T crossings. All
% start on the near bank.
at(farmer, near, 0).
at(I, near, 0) :- item(I).

% takes(I,T): on the crossing after the T-th the farmer takes item I, which is
% on his bank. He takes one item or none.
{ takes(I,T) : item(I), at(I,B,T), at(farmer,B,T) } 1 :- horizon(N), T = 0 .. N - 1.

% The farmer crosses every time, and what he takes crosses with him. What he
% does not take stays.
at(farmer, B2, T+1) :- at(farmer, B1, T), other(B1, B2), horizon(N), T < N.
at(I, B2, T+1) :- takes(I, T), at(I, B1, T), other(B1, B2).
at(I, B, T+1) :- item(I), at(I, B, T), not takes(I, T), horizon(N), T < N.

% Nothing is eaten: an eater and its food share a bank only with the farmer.
:- eats(X, Y), at(X, B, T), at(Y, B, T), not at(farmer, B, T).

% In the end the three are on the far bank.
:- horizon(N), item(I), not at(I, far, N).

#show takes/2.
