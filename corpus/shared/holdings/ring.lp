% A ring of companies.
%
% The companies 1 to n stand in a ring, and each two neighbours make a good
% between them that no other company makes: good I is made by company I and
% the next one round. No company is controlled. The size is the constant n.
%
% Provides:
%   produces(C,G)   "company C makes good G."

#const n = 5.

produces(I, I) :- I = 1 .. n.
produces(I\n+1, I) :- I = 1 .. n.
