% A disjunction of conditional elements, one of them a range.
% @expect sat
% @count 2
% @answer-set { p(1), p(2) }
% @answer-set { q }

p(1..2):#true; q:#true.