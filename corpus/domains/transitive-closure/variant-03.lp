% Transitive closure of chosen edges.
%
% The closure of variant-01 over a part of the edges. Some edges are kept, and
% for every pair that is wanted the second vertex must be reachable from the
% first by kept edges alone. An answer is a set of kept edges.
%
% Here the solver chooses the edges, so the closure stays in the ground
% program. Where the edges are given, a grounder writes it out as facts.
% Variant-01 says what the four variants measure. The recursive rule is that
% of variant-01, an edge and then a path.
%
% Assumed inputs (supplied by a separate instance file):
%   edge(X,Y,W)   "an edge leads from X to Y." A graph input gives each edge
%                 once, and it is read in the direction given.
%                 The weight W is not read.
%   wanted(X,Y)   "Y must be reachable from X by kept edges."

#defined edge/3.
#defined wanted/2.

% Domain encoding

% kept(X,Y): the edge from X to Y is kept.
{ kept(X,Y) : edge(X,Y,_) }.

% reachable_from(X,Y): Y is reachable from X, by one or more kept edges.
reachable_from(X, Y) :- kept(X, Y).
reachable_from(X, Z) :- kept(X, Y), reachable_from(Y, Z).

% For every wanted pair, the second vertex is reachable from the first.
:- wanted(X, Y), not reachable_from(X, Y).

#show kept/2.
