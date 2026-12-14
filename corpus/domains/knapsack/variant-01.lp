% Knapsack.
%
% Pack some of the items, of the greatest total value, without exceeding the
% capacity in weight.
%
% Source: a problem of the Guerin repository. The encoding is written anew.
%
% Assumed inputs (supplied by a separate instance file):
%   item(I)          "I is an item."
%   weight_of(I,W)   "item I weighs W."
%   value_of(I,V)    "item I is worth V."
%   capacity(C)      "the packed items may weigh C in all, and no more."

#defined item/1.
#defined weight_of/2.
#defined value_of/2.
#defined capacity/1.

% Domain encoding

% packed(I): item I is packed.
{ packed(I) } :- item(I).

% The packed items weigh no more than the capacity.
:- capacity(C), #sum{ W, I : packed(I), weight_of(I,W) } > C.

% Solver directives

% The more value the better. clingo reports the value as a negative cost.
#maximize{ V, I : packed(I), value_of(I,V) }.

#show packed/1.
