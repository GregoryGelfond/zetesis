% Labelled edge join.
%
% The edges whose source label exceeds the target label by more than a gap:
% a join of the edges with the labels of both ends, and an arithmetic
% comparison.
%
% Assumed inputs (supplied by a separate instance file):
%   edge(X,Y,W)   "an edge from X to Y with weight W."
%   label(V,L)    "vertex V has label L."
%   gap           the constant that the difference of the labels must exceed.

#defined edge/3.
#defined label/2.

% Domain encoding

% steep(X,Y): the label of X exceeds the label of Y by more than the gap.
steep(X,Y) :-
    edge(X,Y,_),
    label(X,LX),
    label(Y,LY),
    LX > LY + gap.

#show steep/2.
