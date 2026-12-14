% One lamp off, by negated literals in a choice, with no lamp that can be on.
% @expect unsat
%
% Origin: constructed.
% Scale:  fixed, at three lamps.
% Known:  by argument and by the definition.
% Rests on: standalone/one-lamp-off/variant-02.lp.
%
% The program of variant-02 without the choice of the lamps that are on. No
% rule makes a lamp on, and the choice of negated literals makes none on
% either, so all three lamps are off and three elements hold where the bounds
% allow one. There is no answer set.

% lamp(L): L is a lamp.
lamp(1..3).

% on(L): lamp L is on. No rule makes a lamp on.
#defined on/1.

% Exactly one lamp is off.
1 { not on(L) : lamp(L) } 1.

#show on/1.
