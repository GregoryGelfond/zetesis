% Rules with #true and #false in their bodies.
% @expect sat
% @count 1
% @answer-set { open }
%
% Origin: constructed.
% Scale:  fixed, at two atoms.
% Known:  by argument and by the definition.
%
% #true is a literal that holds in every interpretation, and #false one that
% holds in none. A rule whose body is #true always applies, and is a fact: the
% door is open. A rule whose body is #false never applies: nothing makes the
% door locked. A constraint whose body is #false forbids nothing. The one
% answer set holds open and not locked. variant-02 has a constraint whose body
% is #true.

% open: the door is open, by a rule that always applies.
open :- #true.

% locked: the door is locked, by a rule that never applies.
locked :- #false.

% A constraint that never applies.
:- #false.
