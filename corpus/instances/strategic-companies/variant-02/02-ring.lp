% Scenario 02: A ring of companies.
% @expect sat
% @cost { 3 }
% @count optimal 5
%
% Origin: constructed.
% Scale:  n, the number of companies. The cost and the count are those of
%         n = 5: for an odd n, half of n rounded up, and n sets.
% Known:  by argument and by the definition.
%
% Of each two neighbours one is in, so at least half the companies are. For an
% odd n that is every second company round the ring and one more, and the place
% where two stand together can be any of the n. Every set of that size is of
% this kind: no two of the (n - 1) / 2 companies left out are neighbours, so
% each is followed by one that is in, and one company that is in is spare.

#include "../../../domains/strategic-companies/variant-02.lp".
#include "../../../shared/holdings/ring.lp".

#const n = 5.
