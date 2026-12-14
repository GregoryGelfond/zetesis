% One lamp off, by a count of the lamps that are off.
% @expect sat
% @count 3
% @answer-set { on(2), on(3) }
% @answer-set { on(1), on(3) }
% @answer-set { on(1), on(2) }
%
% Origin: constructed.
% Scale:  fixed, at three lamps.
% Known:  by argument and by the definition.
%
% Three lamps, each on or off, and exactly one of them off. A choice of the
% lamps that are on, and a constraint on the count of those off: one answer
% set for each lamp that is off, three. variant-02 says the same by a choice
% of negated literals in a head.

% lamp(L): L is a lamp.
lamp(1..3).

% on(L): lamp L is on. Any of the lamps may be.
{ on(L) : lamp(L) }.

% Exactly one lamp is off.
:- #count{ L : lamp(L), not on(L) } != 1.

#show on/1.
