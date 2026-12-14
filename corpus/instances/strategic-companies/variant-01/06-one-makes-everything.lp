% Scenario 06: One company that makes everything.
% @expect sat
% @count 2
% @answer-set { strategic(combine) }
% @answer-set { strategic(miller), strategic(baker), strategic(brewer) }
%
% Origin: written.
% Scale:  fixed, at 4 companies and 3 goods.
% Known:  by clingo alone.
%
% The combine makes all three goods, and each of the others makes one. A set
% with the combine needs no other company, and a set without it needs all
% three. Both are strategic, and only the first is of the fewest: this is the
% case that tells variant-02 from this one.

#include "../../../domains/strategic-companies/variant-01.lp".

produces(combine, flour; combine, bread; combine, beer).
produces(miller, flour; baker, bread; brewer, beer).
