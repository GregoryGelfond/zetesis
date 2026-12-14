% Boarding with a ticket, a double negation as a head.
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
% The problem of variant-01, with the rule "a passenger who boards has a
% ticket": its head is not not ticket(P). Such a head asks for ticket(P) and
% does not make it true. In the reduct for a candidate it is true where the
% candidate holds ticket(P), and false where it does not; so the rule holds of
% a candidate unless the candidate holds boards(P) without ticket(P). That is
% the constraint of variant-01, and the answer sets are its two. Written
% ticket(P) :- boards(P), the rule would give the stowaway a ticket for
% boarding, and there would be four answer sets.

% passenger(P), ticket(P): P is a passenger; P has a ticket.
passenger(traveller; stowaway).
ticket(traveller).

% boards(P): passenger P boards. Any of the passengers may.
{ boards(P) : passenger(P) }.

% A passenger who boards has a ticket.
not not ticket(P) :- boards(P).

#show ticket/1.
#show boards/1.
