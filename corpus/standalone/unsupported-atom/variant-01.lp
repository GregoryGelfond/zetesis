% Unsupported atom (n = 8), supports stated in the rules themselves.
% @expect unsat
%
% Origin: constructed. A refutation that decides rule bodies is linear in n;
%         one that decides atoms only is exponential.
% Scale:  n, the number of candidate supports. The expectation holds at every n.
% Known:  by argument and by the definition.
% Source: Gebser and Schaub (ICLP 2006), the family of Lemma 1.
%
% paradox must hold, since it follows from its own absence, and so it needs
% another rule to support it. Each of the n candidates asks for left(I) and
% right(I) together, and exactly one of the two holds. No candidate applies,
% and the program has no answer set. variant-02 names each body.

#const n = 8.

index(1..n).

% left(I), right(I): exactly one of the two holds for each index I.
left(I) :- index(I), not right(I).
right(I) :- index(I), not left(I).

% paradox: follows from its own absence, and from any index at which left and
% right hold together.
paradox :- not paradox.
paradox :- left(I), right(I).
