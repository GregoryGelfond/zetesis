% Scenario 03: A ring with one company controlled by its neighbours.
% @expect sat
% @count 3
% @cautious { strategic(1) }
%
% Origin: constructed.
% Scale:  n, the number of companies, three or more. Company 1 is in every
%         set at every such n; the count is that of n = 5.
% Known:  by argument.
%
% Company 1 is controlled by its two neighbours. A set without company 1 must
% hold both of them, to make the two goods that company 1 shares with them, and
% then it must hold company 1 after all. With company 1 in at n = 5, the goods
% between 2 and 3, 3 and 4, and 4 and 5 remain to be made: by 3 and 4, by 3 and
% 5, or by 2 and 4. There is no other way: the good between 3 and 4 needs 3 or
% 4; with 3 in, the good between 4 and 5 needs 4 or 5; with 3 out, 4 is in, and
% the good between 2 and 3 needs 2.

#include "../../../domains/strategic-companies/variant-01.lp".
#include "../../../shared/holdings/ring.lp".

#const n = 5.

controls(2, 1).
controls(n, 1).
