% Boarding with a ticket, a constraint.
% @expect sat
% @count 2
% @answer-set { ticket(traveller) }
% @answer-set { ticket(traveller), boards(traveller) }
%
% Origin: constructed.
% Scale:  fixed, at two passengers.
% Known:  by argument and by the definition.
%
% Two passengers, a traveller with a ticket and a stowaway without one, and
% each may board or not; no one boards without a ticket. The stowaway may not
% board, and the traveller may or may not: two answer sets. Here a constraint
% forbids boarding without a ticket; variant-02 and variant-03 say the same
% with a negation as the head of a rule.

% passenger(P), ticket(P): P is a passenger; P has a ticket.
passenger(traveller; stowaway).
ticket(traveller).

% boards(P): passenger P boards. Any of the passengers may.
{ boards(P) : passenger(P) }.

% No one boards without a ticket.
:- boards(P), not ticket(P).

#show ticket/1.
#show boards/1.
