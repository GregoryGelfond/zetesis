% A disjunction with a negated range, beside choices of its atoms.
% @expect sat
% @count 4
% @answer-set { p(1), p(2), q }
% @answer-set { p(1), q }
% @answer-set { p(2), q }
%
% The remaining answer set is empty, which an @answer-set claim cannot write.

not p(1..2); q. {p(1)}. {p(2)}.