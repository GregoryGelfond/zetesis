% Strategic companies.
%
% A holding owns companies. Each makes goods, and some are controlled by
% others: a company whose controllers are all kept must be kept too. The
% holding wants to sell companies and still make every good. A set of
% companies is strategic when it makes every good, holds every company whose
% controllers it holds, and no smaller set within it does both. Find the
% strategic sets.
%
% The two rules below say only what a set must hold. That nothing can be left
% out is not said. It comes with the meaning of rules without negation: an
% answer set of them is a set that satisfies them and no part of which does.
%
% Source: zetesis's scalability examples; the encoding is the standard one,
% written anew for any number of producers and controllers.
%
% Assumed inputs (supplied by a separate instance file):
%   produces(C,G)   "company C makes good G."
%   controls(D,C)   "company D is one of those that together control C." A
%                   company has one group of controllers; the problem as
%                   published allows several, which would need a name for
%                   the group.

#defined produces/2.
#defined controls/2.

% Domain encoding

% good(G): G is a good. controlled(C): company C is controlled.
good(G) :- produces(_, G).
controlled(C) :- controls(_, C).

% strategic(C): company C is in the set. Every good is made by a company of
% the set.
strategic(C) : produces(C, G) :- good(G).

% A controlled company whose controllers are all in the set is in it.
strategic(C) :- controlled(C), strategic(D) : controls(D, C).

#show strategic/1.
