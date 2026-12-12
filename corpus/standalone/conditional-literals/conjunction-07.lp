% Conditional literals with ranges, pools and #true conditions.
% @expect sat
% @count 4
% @answer-set { p(1), r, s }
% @answer-set { p(2), q, r }
% @answer-set { p(3), r, s }
%
% The remaining answer set is empty, which an @answer-set claim cannot write.

{ p(1..3) } 1.
q :- p(Y..X) : Y = 2, X = 2.
r :- p(X) : #true.
s :- p(X-1;2*(X..X+1)-3) : X=2.
