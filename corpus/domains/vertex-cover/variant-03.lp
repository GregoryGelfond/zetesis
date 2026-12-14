% Minimum-cost vertex cover.
%
% Choose a set of vertices that touches every edge, at the least total cost.
%
% Assumed inputs (supplied by a separate instance file):
%   vertex(V)     "V is a vertex."
%   edge(X,Y,W)   "an edge from X to Y with weight W."
%   cost(V,C)     "choosing vertex V costs C."

#defined vertex/1.
#defined edge/3.
#defined cost/2.

% Domain encoding

% chosen(V): vertex V is in the cover.
{ chosen(V) : vertex(V) }.

% Every edge has an end in the cover. The direction and the weight of an edge
% do not matter.
:- edge(X,Y,_),
   not chosen(X),
   not chosen(Y).

% Solver directives

% Minimize the total cost of the chosen vertices.
#minimize{ C,V : chosen(V), cost(V,C) }.

#show chosen/1.
