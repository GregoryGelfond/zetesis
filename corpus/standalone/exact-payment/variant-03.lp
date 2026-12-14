% Exact payment of an amount the coins cannot make, by an aggregate in a head.
% @expect unsat
%
% Origin: constructed.
% Scale:  fixed, at three coins and an amount of 4.
% Known:  by argument and by the definition.
% Rests on: standalone/exact-payment/variant-01.lp,
%           standalone/exact-payment/variant-02.lp.
%
% The program of variant-02 with an amount of 4. Its head lets any coins be
% chosen and holds every choice to its bound, and no choice of the coins sums
% to 4: variant-01 lists the eight sums. So there is no answer set. An
% aggregate in a head can rule out every choice, as a constraint can.

% coin(C), worth(C,V): C is a coin, and it is worth V.
coin(one; two; five).
worth(one, 1; two, 2; five, 5).

% paid(C): coin C is paid. The coins paid are worth the amount together.
#sum{ V, C : paid(C) : worth(C,V) } = 4.

#show paid/1.
