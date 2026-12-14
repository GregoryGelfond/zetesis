% Scenario 04: A ring where every company is controlled by its neighbours.
% @expect sat
% @cost { 5 }
% @count optimal 1
%
% Origin: constructed.
% Scale:  n, the number of companies, three or more. The cost is n and the
%         count 1 at every such n; they are stated for n = 5.
% Known:  by argument and by the definition.
% Rests on: instances/strategic-companies/variant-01/05-ring-all-controlled.lp.
%
% The case of scenario 05 of variant-01.

#include "../../../domains/strategic-companies/variant-02.lp".
#include "../../../shared/holdings/ring-controlled.lp".

#const n = 5.
