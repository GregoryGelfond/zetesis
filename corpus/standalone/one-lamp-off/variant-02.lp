% One lamp off, by negated literals in a choice.
% @expect sat
% @count 3
% @answer-set { on(2), on(3) }
% @answer-set { on(1), on(3) }
% @answer-set { on(1), on(2) }
%
% Origin: constructed.
% Scale:  fixed, at three lamps.
% Known:  by argument and by the definition.
% Rests on: standalone/one-lamp-off/variant-01.lp.
%
% The problem of variant-01, its constraint written as a choice whose elements
% are the negated literals not on(L), bounded to exactly one. A negated literal
% is no atom to choose: an element not on(L) makes nothing true, and nothing
% false. The bounds hold the candidate to one element that holds, one lamp not
% on, and so the rule is the constraint of variant-01. The lamps on are those
% the other choice takes, and the answer sets are those of variant-01, three.

% lamp(L): L is a lamp.
lamp(1..3).

% on(L): lamp L is on. Any of the lamps may be.
{ on(L) : lamp(L) }.

% Exactly one lamp is off.
1 { not on(L) : lamp(L) } 1.

#show on/1.
