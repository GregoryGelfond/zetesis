% Self-defeating rule (n = 8), premises defined positively.
% @expect unsat
%
% Origin: constructed. A refutation that decides atoms is linear in n; one
%         that decides rule bodies only is exponential.
% Scale:  n, the number of premises. The expectation holds at every n.
% Known:  by argument and by the definition.
% Rests on: standalone/self-defeating-rule/variant-01.lp.
% Source: Gebser and Schaub (ICLP 2006), the family of Lemma 2.
%
% The contradiction of variant-01 with each premise stated the other way
% round: either(I) holds when left(I) holds, or right(I) does. Exactly one of
% the two holds in every candidate, so every premise holds, and the program has
% no answer set.

#const n = 8.

index(1..n).

% left(I), right(I): exactly one of the two holds for each index I.
left(I) :- index(I), not right(I).
right(I) :- index(I), not left(I).

% either(I): at least one of left(I) and right(I) holds.
either(I) :- left(I).
either(I) :- right(I).

% paradox: holds when every premise holds and paradox itself does not.
paradox :- either(I) : index(I); not paradox.
