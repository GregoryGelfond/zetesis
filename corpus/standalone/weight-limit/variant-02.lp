% Weight limit, a comparison as a head.
% @expect sat
% @count 4
% @answer-set { loaded(a), loaded(c) }
% @answer-set { loaded(c) }
% @answer-set { loaded(a) }
%
% Origin: constructed.
% Scale:  fixed, at three parcels.
% Known:  by argument and by the definition.
% Rests on: standalone/weight-limit/variant-01.lp.
%
% The problem of variant-01, with the limit as the head of a rule: W <= 30 for
% each parcel loaded, W its weight. The weights are given, so the comparison is
% true or false of each parcel once the rule is grounded. Where it is true, for
% a and c, the rule holds whatever its body, and asks nothing. Where it is
% false, for b, the rule holds only where its body does not: it forbids loading
% b. That is the constraint of variant-01, and the answer sets are its four.

% parcel(P), weighs(P,W): P is a parcel, and it weighs W.
parcel(a; b; c).
weighs(a, 25; b, 35; c, 30).

% loaded(P): parcel P is loaded. Any of the parcels may be.
{ loaded(P) : parcel(P) }.

% A parcel loaded weighs no more than the limit.
W <= 30 :- loaded(P), weighs(P, W).

#show loaded/1.
