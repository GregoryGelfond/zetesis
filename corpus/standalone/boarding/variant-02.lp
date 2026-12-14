% Boarding with a ticket, a negated literal as a head.
% @expect sat
% @count 2
% @answer-set { ticket(traveller) }
% @answer-set { ticket(traveller), boards(traveller) }
%
% Origin: constructed.
% Scale:  fixed, at two passengers.
% Known:  by argument and by the definition.
% Rests on: standalone/boarding/variant-01.lp.
%
% The problem of variant-01, with the rule "a passenger without a ticket does
% not board": its head is not boards(P). Such a head is not a conclusion but a
% condition on the candidate. In the reduct for a candidate it is true where
% the candidate does not hold boards(P), and false where it does; so the rule
% holds of a candidate unless the candidate satisfies its body and holds
% boards(P), and it makes no atom true. That is the constraint of variant-01,
% and the answer sets are its two.

% passenger(P), ticket(P): P is a passenger; P has a ticket.
passenger(traveller; stowaway).
ticket(traveller).

% boards(P): passenger P boards. Any of the passengers may.
{ boards(P) : passenger(P) }.

% A passenger without a ticket does not board.
not boards(P) :- passenger(P), not ticket(P).

#show ticket/1.
#show boards/1.
