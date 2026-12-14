% The cheapest offer and the highest bid, where no bid is made.
% @expect sat
% @count 1
% @answer-set { cheapest(70), highest(#inf), offered }
%
% Origin: constructed.
% Scale:  fixed, at two offers and no bid.
% Known:  by argument and by the definition.
%
% Two offers, at 80 and 70, and no bid. In clingo's order of terms #inf comes
% before every other term and #sup after every other, numbers among them. The
% #min of the prices is the least of them, 70, and 70 is below #sup, so an
% offer has been made. The #max of no values is #inf, so the highest bid is
% #inf, and #inf is not above itself: no bid has been made. The program has no
% choice, and its one answer set holds cheapest(70), highest(#inf) and offered.

#defined bid/2.

% offer(O,P), bid(B,P): offer O is at price P; bid B is of P. There is no bid.
offer(first, 80; second, 70).

% cheapest(P), highest(P): P is the least price offered; the greatest bid.
cheapest(P) :- P = #min{ Q, O : offer(O,Q) }.
highest(P) :- P = #max{ Q, B : bid(B,Q) }.

% offered, bidden: an offer has been made; a bid has been made.
offered :- cheapest(P), P < #sup.
bidden :- highest(P), P > #inf.

#show cheapest/1.
#show highest/1.
#show offered/0.
#show bidden/0.
