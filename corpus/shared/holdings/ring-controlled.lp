% A ring of companies, each controlled by its two neighbours.
%
% The ring of ring.lp, and every company is controlled by its two neighbours
% together. The size is the constant n, three or more.
%
% Provides:
%   produces(C,G)   "company C makes good G."
%   controls(D,C)   "company D is one of those that together control C."

#const n = 5.

produces(I, I) :- I = 1 .. n.
produces(I\n+1, I) :- I = 1 .. n.

controls(I\n+1, I) :- I = 1 .. n.
controls((I+n-2)\n+1, I) :- I = 1 .. n.
