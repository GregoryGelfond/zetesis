% A #count head aggregate with a conditional element over a range.
% @expect sat
% @count 10
% @answer-set { p(1) }
% @answer-set { p(1), p(2) }
% @answer-set { p(1), p(3) }
% @answer-set { p(1), p(4) }
% @answer-set { p(2) }
% @answer-set { p(2), p(3) }
% @answer-set { p(2), p(4) }
% @answer-set { p(3) }
% @answer-set { p(3), p(4) }
% @answer-set { p(4) }

1#count{X:p(X):X=1..4}2.