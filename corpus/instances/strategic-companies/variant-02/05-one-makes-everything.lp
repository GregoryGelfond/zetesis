% Scenario 05: One company that makes everything.
% @expect sat
% @cost { 1 }
% @count optimal 1
% @answer-set optimal { strategic(combine) }
%
% Origin: written.
% Scale:  fixed, at 4 companies and 3 goods.
% Known:  by the definition.
%
% The case of scenario 06 of variant-01: of its two strategic sets one has one
% company and the other has three.

#include "../../../domains/strategic-companies/variant-02.lp".

produces(combine, flour; combine, bread; combine, beer).
produces(miller, flour; baker, bread; brewer, beer).
