% Bin packing.
%
% Put every item into one of a given number of bins so that no bin holds more
% than the capacity. The bins have numbers, so a packing is found once for
% every way of numbering its bins.
%
% Source: a problem of the Guerin repository. The encoding is written anew.
%
% Assumed inputs (supplied by a separate instance file):
%   item(I)        "I is an item."
%   size_of(I,S)   "item I has size S."
%   capacity(C)    "a bin holds items of total size C, and no more."
%   bins(K)        "there are K bins."

#defined item/1.
#defined size_of/2.
#defined capacity/1.
#defined bins/1.

% Domain encoding

% in(I,B): item I is in bin B. Every item is in one bin.
1 { in(I,B) : B = 1..K } 1 :- item(I), bins(K).

% No bin holds more than the capacity.
:- bins(K), B = 1 .. K, capacity(C), #sum{ S, I : in(I,B), size_of(I,S) } > C.

#show in/2.
