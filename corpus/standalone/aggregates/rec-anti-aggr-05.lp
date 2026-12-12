% A doubly negated recursive #sum.
% @expect sat
% @count 2
% @answer-set { p }
%
% The remaining answer set is empty, which an @answer-set claim cannot write.

p :- not not #sum { 1:p } > 0.