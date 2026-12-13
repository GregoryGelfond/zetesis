% Draw poker: the category of a five-card hand.
%
% Each player is dealt five cards of a standard deck, and the hand is ranked by
% the best of the ten categories it meets, from a high card up to a royal
% flush. An instance may require a player's hand to be of a given category;
% the answer sets are then the hands of that category.
%
% Assumed inputs (supplied by a separate instance file):
%   player(P)       "P is a player."
%   required(P,C)   "the hand of P must be of category C."

#defined player/1.
#defined required/2.

% Domain encoding

% The deck: thirteen ranks in four suits. Ranks 11 to 14 are the jack, the
% queen, the king and the ace.
suit(clubs; diamonds; hearts; spades).
rank(2..14).

% hand(P,R,S): player P holds the card of rank R and suit S.
5 { hand(P,R,S) : rank(R), suit(S) } 5 :-
    player(P).

% There is one deck: no card is in two hands.
:- hand(P1,R,S),
   hand(P2,R,S),
   P1 < P2.

% copies(P,R,N): player P holds N cards of rank R, with N at least 1.
copies(P,R,N) :-
    player(P),
    rank(R),
    N = #count{ S : hand(P,R,S) },
    N > 0.

% held(P,R): player P holds a card that counts as rank R. An ace counts as
% rank 14 and also as rank 1, below the two.
held(P,R) :-
    hand(P,R,_).

held(P,1) :-
    hand(P,14,_).

% run(P,L): the hand of P is five consecutive ranks, the lowest being L.
run(P,L) :-
    held(P,L),
    held(P,L+1),
    held(P,L+2),
    held(P,L+3),
    held(P,L+4).

% suited(P): the five cards of P are of one suit.
suited(P) :-
    player(P),
    suit(S),
    #count{ R : hand(P,R,S) } = 5.

% meets(P,C): the hand of P meets the conditions of category C. A hand can
% meet several: a full house also holds a pair.
meets(P,high_card) :-
    player(P).

meets(P,pair) :-
    copies(P,_,2).

meets(P,two_pair) :-
    copies(P,R1,2),
    copies(P,R2,2),
    R1 < R2.

meets(P,three_of_a_kind) :-
    copies(P,_,3).

meets(P,straight) :-
    run(P,_).

meets(P,flush) :-
    suited(P).

meets(P,full_house) :-
    copies(P,_,3),
    copies(P,_,2).

meets(P,four_of_a_kind) :-
    copies(P,_,4).

meets(P,straight_flush) :-
    run(P,_),
    suited(P).

meets(P,royal_flush) :-
    run(P,10),
    suited(P).

% strength(C,N): category C has strength N; a higher strength wins.
strength(
    high_card,1; pair,2; two_pair,3; three_of_a_kind,4; straight,5;
    flush,6; full_house,7; four_of_a_kind,8; straight_flush,9;
    royal_flush,10
).

% category(P,C): the hand of P is of category C, the strongest it meets.
category(P,C) :-
    player(P),
    strength(C,N),
    N = #max{ M : meets(P,D), strength(D,M) }.

% A required category is the hand's category.
:- required(P,C),
   not category(P,C).

#show hand/3.
#show category/2.
