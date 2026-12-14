% A free atom, by a double negation in a body.
% @expect sat
% @count 2
% @answer-set { on }
%
% Origin: constructed.
% Scale:  fixed, at one atom.
% Known:  by argument and by the definition.
% Rests on: standalone/free-atom/variant-01.lp.
%
% The switch of variant-01, with on supported by its own double negation. In
% the reduct for a candidate, not not on is true where the candidate holds on
% and false where it does not. With on in the candidate the reduct is the fact
% on, whose least model is the candidate; without it the rule goes, and the
% least model is empty, the candidate again. So both candidates are answer
% sets, those of variant-01. A double negation is not the atom itself: on :-
% on supports nothing, and has the one answer set without on.

% on: the switch is on, where it is on.
on :- not not on.
