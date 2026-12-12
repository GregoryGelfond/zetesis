% A comparison chain at the 32-bit integer bounds over a number and a constant.
% @expect sat
% @count 1
% @answer-set { p(1), p(a), q }

p(1).
p(a).
q :- p(X), -0x7FFFFFFF-1 <= X <= 0x7FFFFFFF.
