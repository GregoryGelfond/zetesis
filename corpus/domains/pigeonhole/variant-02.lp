% The pigeonhole problem, a hole for each pigeon.
%
% The problem of variant-01 with the place of a pigeon said as what it is, a
% function: every pigeon is in exactly one hole. Where there are more holes
% than pigeons the two differ, as variant-01 lets a pigeon be in several holes;
% where there are no more, they have the same answer sets.
%
% Source: zetesis's scalability examples, which follow Vaelii's tests of its
%         ASP backend; the encoding is the standard one.
%
% Assumed inputs: those of variant-01.

#defined pigeon/1.
#defined hole/1.

% Domain encoding

% in(P,H): pigeon P is in hole H. Every pigeon is in exactly one hole.
1 { in(P,H) : hole(H) } 1 :- pigeon(P).

% No hole holds two pigeons.
:- in(P, H), in(Q, H), P < Q.

#show in/2.
