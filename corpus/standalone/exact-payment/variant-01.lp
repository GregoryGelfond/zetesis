% Exact payment, the coins chosen and their sum held by a constraint.
% @expect sat
% @count 1
% @answer-set { paid(one), paid(five) }
%
% Origin: constructed.
% Scale:  fixed, at three coins and an amount of 6.
% Known:  by argument and by the definition.
%
% Three coins, worth 1, 2 and 5, and an amount of 6 to pay with some of them,
% each coin paid once at most. The eight choices of coins have the sums 0, 1,
% 2, 3, 5, 6, 7 and 8, no two alike, so exactly one choice pays 6: the coins of
% 1 and 5. Here the coins are chosen freely and a constraint keeps the choices
% whose sum is the amount; variant-02 says the same by an aggregate in a head.

% coin(C), worth(C,V): C is a coin, and it is worth V.
coin(one; two; five).
worth(one, 1; two, 2; five, 5).

% paid(C): coin C is paid. Any of the coins may be.
{ paid(C) : coin(C) }.

% The coins paid are worth the amount together.
:- #sum{ V, C : paid(C), worth(C,V) } != 6.

#show paid/1.
