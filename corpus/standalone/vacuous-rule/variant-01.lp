% A rule whose head is #true.
% @expect sat
% @count 4
% @answer-set { rain }
% @answer-set { rain, umbrella }
% @answer-set { umbrella }
%
% Origin: constructed.
% Scale:  fixed, at two atoms.
% Known:  by argument and by the definition.
%
% rain and umbrella are chosen freely, and one rule has #true as its head.
% #true holds in every interpretation, so every interpretation satisfies the
% rule, and the rule makes no atom true: it removes no answer set and adds no
% atom to one. The answer sets are those of the choice alone, its four subsets
% of the two atoms. Among them is rain without an umbrella, which the rule's
% body describes and does not forbid; with #false as its head the rule would
% be a constraint that forbids it.

% rain, umbrella: it rains; an umbrella is taken. Either may hold.
{ rain; umbrella }.

% A rule that every choice satisfies.
#true :- rain, not umbrella.
