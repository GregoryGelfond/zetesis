% The pigeonhole problem.
%
% Put every pigeon into a hole, and no two pigeons into one hole. With fewer
% holes than pigeons it cannot be done, and the program then has no answer set:
% that is the pigeonhole principle.
%
% Here the problem is said as a formula says it. A pigeon may be put into any
% of the holes, into several of them too, and two constraints rule out a
% pigeon without a hole and a hole with two pigeons.
%
% Source: zetesis's scalability examples, which follow Vaelii's tests of its
%         ASP backend; the encoding is the standard one, with housed/1, the
%         pigeon in a hole, its own.
%
% Assumed inputs (supplied by a separate instance file):
%   pigeon(P)   "P is a pigeon."
%   hole(H)     "H is a hole."

#defined pigeon/1.
#defined hole/1.

% Domain encoding

% in(P,H): pigeon P is in hole H.
{ in(P,H) } :- pigeon(P), hole(H).

% housed(P): pigeon P is in a hole.
housed(P) :- in(P, _).

% Every pigeon is in a hole.
:- pigeon(P), not housed(P).

% No hole holds two pigeons.
:- in(P, H), in(Q, H), P < Q.

#show in/2.
