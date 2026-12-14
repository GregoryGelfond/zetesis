% Exact payment, by an aggregate in a head.
% @expect sat
% @count 1
% @answer-set { paid(one), paid(five) }
%
% Origin: constructed.
% Scale:  fixed, at three coins and an amount of 6.
% Known:  by argument and by the definition.
% Rests on: standalone/exact-payment/variant-01.lp.
%
% The problem of variant-01, its choice and its constraint said in one rule
% whose head is an aggregate. Where the rule's body holds, as an empty body
% always does, such a head lets the atom of each of its elements be chosen,
% here paid(C) for each coin C that has a worth, and holds the choice to the
% aggregate's bound: the coins paid are worth 6 together. Those are the choice
% and the constraint of variant-01, and so are its answer sets: one, the coins
% of 1 and 5.

% coin(C), worth(C,V): C is a coin, and it is worth V.
coin(one; two; five).
worth(one, 1; two, 2; five, 5).

% paid(C): coin C is paid. The coins paid are worth the amount together.
#sum{ V, C : paid(C) : worth(C,V) } = 6.

#show paid/1.
