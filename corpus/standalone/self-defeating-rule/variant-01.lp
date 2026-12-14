% Self-defeating rule (n = 8), premises defined through default negation.
% @expect unsat
%
% Origin: constructed. A refutation that decides a premise is linear in n; one
%         that decides only atoms under default negation is exponential.
% Scale:  n, the number of premises. The expectation holds at every n.
% Known:  by argument and by the definition.
% Source: Anger, Gebser, Janhunen and Schaub (ECAI 2006), the family Pi_a^n.
%
% One rule defeats itself: paradox holds when every premise holds and paradox
% does not. Each premise not_both(I) holds in every candidate, since exactly
% one of left(I) and right(I) does. So the rule is applicable whenever paradox
% is false, and the program has no answer set.

#const n = 8.

index(1..n).

% left(I), right(I): exactly one of the two holds for each index I.
left(I) :- index(I), not right(I).
right(I) :- index(I), not left(I).

% not_both(I): at least one of left(I) and right(I) does not hold.
not_both(I) :- index(I), not left(I).
not_both(I) :- index(I), not right(I).

% paradox: holds when every premise holds and paradox itself does not.
paradox :- not_both(I) : index(I); not paradox.
