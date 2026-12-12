% A #max assignment over a choice; the empty maximum is #inf.
% @expect sat
% @count 2
% @answer-set { p, q(p) }
% @answer-set { q(#inf) }

{p}. q(M):-M=#max{p:p}.