% Scenario 01: A village of four companies.
% @expect sat
% @cost { 3 }
% @count optimal 2
% @answer-set optimal { strategic(dairy), strategic(bakery), strategic(mill) }
% @answer-set optimal { strategic(dairy), strategic(bakery), strategic(farm) }
%
% Origin: written.
% Scale:  fixed, at 4 companies and 4 goods.
% Known:  by the definition.
%
% The case of scenario 01 of variant-01: its two sets are of three companies.

#include "../../../domains/strategic-companies/variant-02.lp".

produces(mill, flour; farm, flour).
produces(bakery, bread; mill, bread).
produces(dairy, milk; farm, milk).
produces(dairy, cheese).

controls(mill, bakery; dairy, bakery).
