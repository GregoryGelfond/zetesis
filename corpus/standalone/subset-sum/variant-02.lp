% Select distinct items whose weights n+1..2*n sum to target.
% @expect unsat
% @count 0
% @note At n=8 the weights are 9..16. No singleton reaches 17 and the smallest pair weighs 19.
% @note More generally target=2*n+1 is unattainable; target=2*n+3 selects exactly items 1 and 2 for n>=2.
%
% The item identity remains in the sum tuple, independently of its weight.

#const n = 8.
#const target = 17.

item(1..n).
weight(I,n+I) :- item(I).
{ selected(I) : item(I) }.
:- #sum { W,I : selected(I), weight(I,W) } != target.

#show selected/1.
