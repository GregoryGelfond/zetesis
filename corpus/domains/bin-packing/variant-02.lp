% Bin packing, the fewest bins.
%
% Put every item into a bin so that no bin holds more than the capacity, and
% use as few bins as possible. Where variant-01 is told the number of bins,
% this variant minimizes it, with as many bins to choose from as items.
%
% Source: a problem of the Guerin repository. The encoding is written anew.
%
% Assumed inputs (supplied by a separate instance file):
%   item(I)        "I is an item."
%   size_of(I,S)   "item I has size S."
%   capacity(C)    "a bin holds items of total size C, and no more."

#defined item/1.
#defined size_of/2.
#defined capacity/1.

% Domain encoding

% bin(B): B is a bin. One for each item is always enough.
bin(1..N) :- N = #count{ I : item(I) }.

% in(I,B): item I is in bin B. Every item is in one bin.
1 { in(I,B) : bin(B) } 1 :- item(I).

% No bin holds more than the capacity.
:- bin(B), capacity(C), #sum{ S, I : in(I,B), size_of(I,S) } > C.

% used(B): bin B holds an item.
used(B) :- in(_, B).

% Solver directives

% The fewer bins used the better.
#minimize{ 1, B : used(B) }.

#show in/2.
