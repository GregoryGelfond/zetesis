% Scenario 05: A ring where every company is controlled by its neighbours.
% @expect sat
% @count 1
% @answer-set { strategic(1), strategic(2), strategic(3), strategic(4),
%               strategic(5) }
%
% Origin: constructed.
% Scale:  n, the number of companies, three or more. The one set is that of
%         all companies at every such n; it is stated for n = 5.
% Known:  by argument.
%
% A set that makes every good holds one of each two neighbours, so both
% neighbours of a company left out are in, and they control it: no company
% can be left out. It is the case where the disjunction is more than a
% choice: of two companies in one head each depends on the other through
% control.

#include "../../../domains/strategic-companies/variant-01.lp".
#include "../../../shared/holdings/ring-controlled.lp".

#const n = 5.
