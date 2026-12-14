% Items of one size.
%
% There are n items, each of size 3. The size of the family is the constant n.
%
% Provides:
%   item(I)        "I is an item."
%   size_of(I,S)   "item I has size S."

#const n = 5.

item(1..n).
size_of(I, 3) :- item(I).
