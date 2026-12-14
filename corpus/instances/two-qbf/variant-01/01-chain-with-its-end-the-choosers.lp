% Scenario 01: A chain of implications whose last variable is the chooser's.
% @expect sat
% @count 1
% @answer-set { chosen(6,false) }
%
% Origin: constructed.
% Scale:  n, the number of variables. The expectation holds at every n of one or
%         more; the
%         answer set is that of n = 6.
% Known:  by argument.
%
% The chain makes every variable true. If the chooser makes the last one
% true, the opponent makes the others true and wins. If it makes the last one
% false, the chain cannot hold.

#include "../../../domains/two-qbf/variant-01.lp".
#include "../../../shared/formulas/implication-chain.lp".

#const n = 6.

chooser(n).
