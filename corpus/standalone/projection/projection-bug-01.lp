% Anonymous variables inside a tuple argument.
% @expect sat
% @count 1
% @answer-set { p(1), p(2), q((1,x),2) }

q((1,x),2).
p(A) :- q((A,_),_).
p(B) :- q((A,_),B).
