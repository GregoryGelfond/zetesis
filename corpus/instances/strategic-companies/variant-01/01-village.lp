% Scenario 01: A village of four companies.
% @expect sat
% @count 2
% @answer-set { strategic(dairy), strategic(bakery), strategic(mill) }
% @answer-set { strategic(dairy), strategic(bakery), strategic(farm) }
%
% Origin: written.
% Scale:  fixed, at 4 companies and 4 goods.
% Known:  by clingo alone.
%
% Only the dairy makes cheese, so it is kept, and with it the milk is made.
% Flour needs the mill or the farm. With the mill, the bakery follows, being
% controlled by the mill and the dairy, and all is made. With the farm and
% without the mill, bread needs the bakery.

#include "../../../domains/strategic-companies/variant-01.lp".

produces(mill, flour; farm, flour).
produces(bakery, bread; mill, bread).
produces(dairy, milk; farm, milk).
produces(dairy, cheese).

controls(mill, bakery; dairy, bakery).
