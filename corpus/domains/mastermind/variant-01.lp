% Mastermind: the codes consistent with scored guesses.
%
% A code gives one colour to each position; a colour may repeat. A guess is a
% code too, and its score has two parts: the number of positions where guess
% and code agree, and the number of further pegs of the guess whose colour is
% in the code at another position. The answer sets are the codes that give
% every guess its recorded score.
%
% Assumed inputs (supplied by a separate instance file):
%   position(P)    "P is a position of the code."
%   colour(C)      "C is a colour."
%   guess(G,P,C)   "guess G has colour C at position P."
%   score(G,B,W)   "guess G scored B exact pegs and W misplaced pegs."

#defined position/1.
#defined colour/1.
#defined guess/3.
#defined score/3.

% Domain encoding

% code(P,C): the code has colour C at position P.
1 { code(P,C) : colour(C) } 1 :-
    position(P).

% exact(G,P): guess G has the code's colour at position P.
exact(G,P) :-
    guess(G,P,C),
    code(P,C).

% common(G,C,N): guess G and the code share N pegs of colour C, wherever they
% are: the smaller of the colour's count in the guess and its count in the
% code.
common(G,C,N) :-
    guess(G,_,C),
    InGuess = #count{ P : guess(G,P,C) },
    InCode = #count{ P : code(P,C) },
    N = #min{ InGuess; InCode }.

% feedback(G,B,W): the code gives guess G the score B exact and W misplaced.
% The shared pegs that are not exact are the misplaced ones.
feedback(G,B,Shared - B) :-
    guess(G,_,_),
    B = #count{ P : exact(G,P) },
    Shared = #sum{ N,C : common(G,C,N) }.

% The code gives every guess its recorded score.
:- score(G,B,W),
   not feedback(G,B,W).

#show code/2.
