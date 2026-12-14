% Unsupported atom (n = 8), supports stated through default negation.
% @expect unsat
%
% Origin: constructed. The choices of a solver that decides atoms only are
%         exponential in n.
% Scale:  n, the number of candidate supports. The expectation holds at every n.
% Known:  by argument and by the definition.
% Rests on: standalone/unsupported-atom/variant-01.lp.
% Source: Anger, Gebser, Janhunen and Schaub (ECAI 2006), the family Pi_B^n.
%
% As variant-01, with each candidate support asking that neither left(I) nor
% right(I) hold. Exactly one of the two holds, so no candidate applies, and the
% program has no answer set. variant-04 names each body.

#const n = 8.

index(1..n).

% left(I), right(I): exactly one of the two holds for each index I.
left(I) :- index(I), not right(I).
right(I) :- index(I), not left(I).

% paradox: follows from its own absence, and from any index at which neither
% left nor right holds.
paradox :- not paradox.
paradox :- index(I), not left(I), not right(I).
