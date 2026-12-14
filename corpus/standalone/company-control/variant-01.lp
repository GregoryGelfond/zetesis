% Control of companies, through the shares held by those controlled.
% @expect sat
% @count 1
% @answer-set { controls(a,b), controls(a,c) }
%
% Origin: constructed.
% Scale:  fixed, at three companies.
% Known:  by argument and by the definition.
%
% A company controls another when the shares of it that it holds, with those
% held by the companies it controls, are more than half. Company a holds 60 per
% cent of b and 30 of c, and b holds 30 of c. The definition of control reads
% itself through a sum: a cycle through an aggregate. Its meaning here is
% clingo's; other semantics of aggregates in recursion exist, and on such a
% program they may give other answer sets. Every share is above zero, so a sum
% only grows as a company controls more, and, as for rules without negation,
% the one answer set is the least set closed under the rule, found a step at a
% time. a holds 60 of b: a controls b. Then a holds 30 of c, and b, which a
% controls, 30 more: 60, and a controls c. No other sum passes 50: b holds 30
% of c and controls nothing, c holds nothing, and no one holds any of a.

% company(C): C is a company.
company(a; b; c).

% holds(X,Y,S): company X holds S per cent of the shares of company Y.
holds(a, b, 60; a, c, 30; b, c, 30).

% controls(X,Y): X controls Y: the shares of Y that X holds, and those held by
% the companies X controls, are more than half.
controls(X, Y) :-
    company(X),
    company(Y),
    X != Y,
    #sum{ S : holds(X,Y,S); S, Z : holds(Z,Y,S), controls(X,Z) } > 50.

#show controls/2.
