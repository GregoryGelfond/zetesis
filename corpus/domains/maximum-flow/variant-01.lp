% Maximum flow.
%
% Send as much as possible from the source to the sink of a network. Each edge
% carries a whole amount up to its capacity, and whatever enters a vertex other
% than the source and the sink leaves it.
%
% Source: a problem of the Guerin repository. The encoding is written anew.
%
% Assumed inputs (supplied by a separate instance file):
%   vertex(V)     "V is a vertex."
%   edge(X,Y,C)   "an edge from X to Y carries at most C."
%   source(V)     "V is the source."
%   sink(V)       "V is the sink."

#defined vertex/1.
#defined edge/3.
#defined source/1.
#defined sink/1.

% Domain encoding

% flow(X,Y,F): the edge from X to Y carries F, an amount up to its capacity.
1 { flow(X,Y,F) : F = 0..C } 1 :- edge(X, Y, C).

% What enters a vertex other than the source and the sink leaves it.
:- vertex(V), not source(V), not sink(V), #sum{ F, X : flow(X,V,F); -F, Y : flow(V,Y,F) } != 0.

% Solver directives

% The more reaches the sink the better. clingo reports the flow as a negative
% cost.
#maximize{ F, X : flow(X,T,F), sink(T); -F, Y : flow(T,Y,F), sink(T) }.

#show flow/3.
