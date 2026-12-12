% A conditional literal over a range in a body.
% @expect sat
% @count 2
% @answer-set { a(1), a(2), a(3), c, q }
% @answer-set { a(3) }

{c}.
a(1):-c.
a(2):-c.
a(3).
q:-a(X):X=1..3.
