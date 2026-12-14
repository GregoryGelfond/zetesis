% Items worth their weight.
%
% There are n items; the i-th weighs i and is worth i. The size is the constant
% n.
%
% Provides:
%   item(I)          "I is an item."
%   weight_of(I,W)   "item I weighs W."
%   value_of(I,V)    "item I is worth V."

#const n = 7.

item(1..n).
weight_of(I, I) :- item(I).
value_of(I, I) :- item(I).
