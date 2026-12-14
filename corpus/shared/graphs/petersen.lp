% The Petersen graph.
%
% An outer five-cycle o1 .. o5, an inner five-pointed star i1 .. i5, and a spoke
% from each outer vertex to the inner vertex of the same number: ten vertices
% and fifteen edges. The graph has no size to set.
%
% Provides:
%   vertex(V)   "V is a vertex."
%   edge(X,Y,W) "an edge joins X and Y."
%               Every weight W is 1.

vertex(o1; o2; o3; o4; o5; i1; i2; i3; i4; i5).

% The outer cycle, the inner star, and the spokes.
edge(o1, o2, 1; o2, o3, 1; o3, o4, 1; o4, o5, 1; o5, o1, 1).
edge(i1, i3, 1; i3, i5, 1; i5, i2, 1; i2, i4, 1; i4, i1, 1).
edge(o1, i1, 1; o2, i2, 1; o3, i3, 1; o4, i4, 1; o5, i5, 1).
