% A #min assignment over a choice of exactly two atoms.
% @expect sat
% @count 6
% @answer-set { p(1), p(2), q(1) }
% @answer-set { p(1), p(3), q(1) }
% @answer-set { p(1), p(4), q(1) }
% @answer-set { p(2), p(3), q(2) }
% @answer-set { p(2), p(4), q(2) }
% @answer-set { p(3), p(4), q(3) }

2{p(1..4)}2. q(M):-M=#min{X:p(X)}.