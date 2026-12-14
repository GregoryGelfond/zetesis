% Transitive closure.
%
% Find every pair of vertices that a path joins: Y is reachable from X when one
% or more edges lead from X to Y. An edge has a direction. A vertex is
% reachable from itself only where a path leads back to it.
%
% This problem is in the corpus to be measured, and its four variants stand
% side by side on purpose. A closure is commonly written in two forms. This
% variant follows an edge and then a path. Variant-02 follows a path and then
% a path. The answer sets are the same, and the cost often is not. The cost is
% counted in the instances of the recursive rule whose body can hold: a
% grounder such as clingo's takes these and no others. The rule here has such
% an instance for each edge and each vertex reachable from the end of that
% edge: at most edges times vertices. The rule of variant-02 has one for each
% X, Y and Z with a path from X to Y and a path from Y to Z: up to the cube of
% the vertices. On the line of n vertices that is (n-1)(n-2)/2 instances
% against n(n-1)(n-2)/6. Variant-02 is there to show this cost. It is not a
% model to follow.
%
% The edges come in two ways, and each shows the cost in another place. Here
% and in variant-02 the edges are given. A grounder such as clingo's then
% works out the closure and writes it as facts, the same facts for both
% forms, so the cost is the grounder's work. In variant-03 and variant-04 the
% edges are chosen. The instances then stay in the ground program, so the
% cost is its size and the search over it.
%
% Assumed inputs (supplied by a separate instance file):
%   edge(X,Y,W) "an edge leads from X to Y." A graph input gives each edge
%               once, and it is read in the direction given.
%               The weight W is not read.

#defined edge/3.

% Domain encoding

% reachable_from(X,Y): Y is reachable from X, by one or more edges.
reachable_from(X, Y) :- edge(X, Y, _).
reachable_from(X, Z) :- edge(X, Y, _), reachable_from(Y, Z).

#show reachable_from/2.
