% Companies of which every two make a good.
%
% The companies are 1 to n, and for every two of them there is a good that
% those two make and no other company does. No company is controlled. The
% size is the constant n.
%
% Provides:
%   produces(C,G)   "company C makes good G."

#const n = 5.

produces(I, (I,J)) :- I = 1 .. n, J = 1 .. n, I < J.
produces(J, (I,J)) :- I = 1 .. n, J = 1 .. n, I < J.
