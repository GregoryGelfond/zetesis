% Control of companies, where the sums for two controls read each other.
% @expect sat
% @count 1
% @answer-set { controls(x,a), controls(x,b) }
%
% Origin: constructed.
% Scale:  fixed, at three companies.
% Known:  by argument and by the definition.
% Rests on: standalone/company-control/variant-01.lp.
%
% The rule of variant-01, and so its meaning, clingo's; other semantics of
% aggregates in recursion exist, and on such a program they may give other
% answer sets. Company x holds 60 per cent of a and 60 of b; a holds 10 of b,
% and b 10 of a. The sum for x and a reads whether x controls b, and the sum
% for x and b whether x controls a. The one answer set is the least set closed
% under the rule, as in variant-01. x holds 60 of a and 60 of b, each more than
% half, so x controls both at the first step, whatever the other sum reads;
% then each sum is 70, and nothing changes. No other sum passes 50: a and b
% hold 10 of each other and control nothing, and no one holds any of x.

% company(C): C is a company.
company(x; a; b).

% holds(X,Y,S): company X holds S per cent of the shares of company Y.
holds(x, a, 60; x, b, 60; a, b, 10; b, a, 10).

% controls(X,Y): X controls Y: the shares of Y that X holds, and those held by
% the companies X controls, are more than half.
controls(X, Y) :-
    company(X),
    company(Y),
    X != Y,
    #sum{ S : holds(X,Y,S); S, Z : holds(Z,Y,S), controls(X,Z) } > 50.

#show controls/2.
