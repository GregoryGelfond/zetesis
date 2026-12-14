% Deposits and the balance of an account, by #sum+ and #sum.
% @expect sat
% @count 1
% @answer-set { deposited(70), balance(40) }
%
% Origin: constructed.
% Scale:  fixed, at four changes.
% Known:  by argument and by the definition.
%
% Four changes to an account, each a signed amount: 30 in, 20 out, 40 in and 10
% out. #sum adds every amount, 30 - 20 + 40 - 10 = 40, the balance; #sum+ adds
% only those above zero, 30 + 40 = 70, what was deposited. The program has no
% choice, and its one answer set holds both.

% change(T,A): change T is of the signed amount A.
change(1, 30; 2, -20; 3, 40; 4, -10).

% deposited(S): S was put in, the amounts above zero added.
deposited(S) :- S = #sum+{ A, T : change(T,A) }.

% balance(S): S is the balance, every amount added.
balance(S) :- S = #sum{ A, T : change(T,A) }.

#show deposited/1.
#show balance/1.
