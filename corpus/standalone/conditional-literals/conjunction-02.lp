% A conditional literal in a positive cycle.
% @expect sat
% @count 1
% @answer-set { a, b, c }

a:-b:c.
c:-a.
b:-c.
