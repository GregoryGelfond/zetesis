% Control of companies, where two would be controlled only through each other.
% @expect sat
% @count 1
% @answer-set { controls(x,c) }
%
% Origin: constructed.
% Scale:  fixed, at four companies.
% Known:  by argument and by the definition.
% Rests on: standalone/company-control/variant-01.lp.
%
% The rule of variant-01, and so its meaning, clingo's; other semantics of
% aggregates in recursion exist, and on such a program they may give other
% answer sets. Company x holds 40 per cent of a, 40 of b and 60 of c; a holds
% 20 of b, and b 20 of a. The one answer set is the least set closed under the
% rule, as in variant-01. x holds 60 of c: x controls c. x holds 40 of a, and
% would have 60 if it controlled b; it holds 40 of b, and would have 60 if it
% controlled a. Neither step can be taken first, and the least closed set holds
% neither: a cycle through the sum supports nothing, as a positive loop does
% not. No other sum passes 50: a and b hold 20 of each other and control
% nothing, c holds nothing, and no one holds any of x.

% company(C): C is a company.
company(x; a; b; c).

% holds(X,Y,S): company X holds S per cent of the shares of company Y.
holds(x, a, 40; x, b, 40; x, c, 60; a, b, 20; b, a, 20).

% controls(X,Y): X controls Y: the shares of Y that X holds, and those held by
% the companies X controls, are more than half.
controls(X, Y) :-
    company(X),
    company(Y),
    X != Y,
    #sum{ S : holds(X,Y,S); S, Z : holds(Z,Y,S), controls(X,Z) } > 50.

#show controls/2.
