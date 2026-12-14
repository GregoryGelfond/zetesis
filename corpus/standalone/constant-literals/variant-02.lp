% A constraint whose body is #true.
% @expect unsat
%
% Origin: constructed.
% Scale:  fixed, at one atom.
% Known:  by argument and by the definition.
%
% The door may be open or not, and a constraint has the body #true, which
% holds in every interpretation. So every candidate satisfies the body and
% violates the constraint, whatever is chosen, and there is no answer set.

% open: the door is open. It may be.
{ open }.

% A constraint that always applies.
:- #true.
