% Strategic companies, the smallest sets.
%
% Of the sets that make every good and hold every company whose controllers
% they hold, find those of the fewest companies. Each is a strategic set of
% variant-01, since a set of the fewest has no smaller set within it; a
% strategic set need not be one of the fewest. Here the set is chosen freely
% and held to its two conditions by constraints.
%
% Source: zetesis's scalability examples. The encoding is written anew.
%
% Assumed inputs: those of variant-01.

#defined produces/2.
#defined controls/2.

% Domain encoding

% company(C): C is a company. good(G): G is a good. controlled(C): company C
% is controlled.
company(C) :- produces(C, _).
company(C) :- controls(C, _).
company(C) :- controls(_, C).
good(G) :- produces(_, G).
controlled(C) :- controls(_, C).

% strategic(C): company C is in the set.
{ strategic(C) } :- company(C).

% Every good is made by a company of the set.
:- good(G), not strategic(C) : produces(C, G).

% A controlled company whose controllers are all in the set is in it.
:- controlled(C), not strategic(C), strategic(D) : controls(D, C).

% Solver directives

% The fewer companies the better.
#minimize{ 1, C : strategic(C) }.

#show strategic/1.
