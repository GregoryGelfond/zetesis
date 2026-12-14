% Unsupported atom (n = 8), supports named and stated through default negation.
% @expect unsat
%
% Origin: constructed. A refutation that decides neither(I) is linear in n.
% Scale:  n, the number of candidate supports. The expectation holds at every n.
% Known:  by argument and by the definition.
% Rests on: standalone/unsupported-atom/variant-03.lp.
% Source: Anger, Gebser, Janhunen and Schaub (ECAI 2006), the family Pi_B^n,
%         with its bodies named.
%
% The program of variant-03 with the concept its rules use given a name:
% neither(I) holds when neither left(I) nor right(I) does. Nothing else
% changes, and the program has no answer set for the same reason.

#const n = 8.

index(1..n).

% left(I), right(I): exactly one of the two holds for each index I.
left(I) :- index(I), not right(I).
right(I) :- index(I), not left(I).

% neither(I): neither left(I) nor right(I) holds.
neither(I) :- index(I), not left(I), not right(I).

% paradox: follows from its own absence, and from any index at which neither
% holds.
paradox :- not paradox.
paradox :- neither(I).
