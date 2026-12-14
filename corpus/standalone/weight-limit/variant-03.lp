% Weight limit, with a parcel above it that must be loaded.
% @expect unsat
%
% Origin: constructed.
% Scale:  fixed, at three parcels.
% Known:  by argument and by the definition.
% Rests on: standalone/weight-limit/variant-02.lp.
%
% The program of variant-02, where parcel b, of 35, must be loaded. Its rule
% whose head is a comparison forbids loading b, so no choice satisfies both,
% and there is no answer set.

% parcel(P), weighs(P,W): P is a parcel, and it weighs W.
parcel(a; b; c).
weighs(a, 25; b, 35; c, 30).

% loaded(P): parcel P is loaded. Any of the parcels may be, and b must be.
{ loaded(P) : parcel(P) }.
loaded(b).

% A parcel loaded weighs no more than the limit.
W <= 30 :- loaded(P), weighs(P, W).

#show loaded/1.
