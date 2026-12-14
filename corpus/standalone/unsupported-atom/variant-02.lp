% Unsupported atom (n = 8), supports named.
% @expect unsat
%
% Origin: constructed. A refutation that decides both(I) is linear in n.
% Scale:  n, the number of candidate supports. The expectation holds at every n.
% Known:  by argument and by the definition.
% Rests on: standalone/unsupported-atom/variant-01.lp.
% Source: Gebser and Schaub (ICLP 2006), the family of Lemma 1, with its bodies
%         named.
%
% The program of variant-01 with the concept its rules use given a name:
% both(I) holds when left(I) and right(I) hold together. Nothing else changes,
% and the program has no answer set for the same reason.

#const n = 8.

index(1..n).

% left(I), right(I): exactly one of the two holds for each index I.
left(I) :- index(I), not right(I).
right(I) :- index(I), not left(I).

% both(I): left(I) and right(I) hold together.
both(I) :- left(I), right(I).

% paradox: follows from its own absence, and from any index at which both holds.
paradox :- not paradox.
paradox :- both(I).
