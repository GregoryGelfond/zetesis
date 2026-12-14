% A free atom, by a negation in a disjunctive head.
% @expect sat
% @count 2
% @answer-set { on }
%
% Origin: constructed.
% Scale:  fixed, at one atom.
% Known:  by argument and by the definition.
% Rests on: standalone/free-atom/variant-01.lp.
%
% The switch of variant-01, as the disjunction "on, or not on". In the reduct
% for a candidate, not on is true where the candidate does not hold on and
% false where it does. With on in the candidate the head is on or false, so the
% reduct is the fact on, whose one minimal model is the candidate; without it
% the head is true, and the empty set, the candidate, is the minimal model. So
% both candidates are answer sets, those of variant-01. clingo's grounder
% writes the rule as on :- not not on, the rule of variant-02.

% on: the switch is on, or it is not.
on ; not on.
