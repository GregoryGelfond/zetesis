% A #sum assignment over a choice.
% @expect sat
% @count 2
% @answer-set { p, q(1) }
% @answer-set { q(0) }

{p}. q(M):-M=#sum{1:p}.