% Boarding with a ticket, where every passenger boards.
% @expect unsat
%
% Origin: constructed.
% Scale:  fixed, at two passengers.
% Known:  by argument and by the definition.
% Rests on: standalone/boarding/variant-02.lp.
%
% The program of variant-02 with every passenger boarding, the choice made a
% rule. The stowaway boards and has no ticket, which the rule whose head is not
% boards(P) forbids, so there is no answer set. A negated literal as a head can
% rule out every candidate, as a constraint can.

% passenger(P), ticket(P): P is a passenger; P has a ticket.
passenger(traveller; stowaway).
ticket(traveller).

% boards(P): passenger P boards. Every passenger does.
boards(P) :- passenger(P).

% A passenger without a ticket does not board.
not boards(P) :- passenger(P), not ticket(P).

#show ticket/1.
#show boards/1.
