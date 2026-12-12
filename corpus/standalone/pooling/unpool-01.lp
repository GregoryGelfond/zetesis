% A pool on the right of a comparison in a body.
% @expect sat
% @count 1
% @answer-set { a(1), a(2), a(4) }

a(X) :- X=(1;2;4).