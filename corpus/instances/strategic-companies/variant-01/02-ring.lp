% Scenario 02: A ring of companies.
% @expect sat
% @count 5
%
% Origin: constructed.
% Scale:  n, the number of companies. The count is that of n = 5.
% Known:  by argument.
%
% A set makes every good when of each two neighbours it holds one. It is
% strategic when no company can be left out of it without two neighbours being
% out together. At n = 5 such a set leaves out two companies that are not
% neighbours, and there are 5 such pairs: three left out would include two
% neighbours, and a set that leaves out fewer than two can lose one more.

#include "../../../domains/strategic-companies/variant-01.lp".
#include "../../../shared/holdings/ring.lp".

#const n = 5.
