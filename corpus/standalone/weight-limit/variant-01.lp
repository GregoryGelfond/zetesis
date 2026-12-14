% Weight limit, a constraint.
% @expect sat
% @count 4
% @answer-set { loaded(a), loaded(c) }
% @answer-set { loaded(c) }
% @answer-set { loaded(a) }
%
% Origin: constructed.
% Scale:  fixed, at three parcels.
% Known:  by argument and by the definition.
%
% Choose which of three parcels, of 25, 35 and 30, to load, with none loaded
% above the limit of 30. Parcels a and c may each be loaded or not, and b may
% not: four choices. variant-02 states the limit as a comparison in a head.

% parcel(P), weighs(P,W): P is a parcel, and it weighs W.
parcel(a; b; c).
weighs(a, 25; b, 35; c, 30).

% loaded(P): parcel P is loaded. Any of the parcels may be.
{ loaded(P) : parcel(P) }.

% No parcel loaded weighs more than the limit.
:- loaded(P), weighs(P, W), W > 30.

#show loaded/1.
