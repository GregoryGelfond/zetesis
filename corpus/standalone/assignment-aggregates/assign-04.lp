% A #min assignment over a choice; the empty minimum is #sup.
% @expect sat
% @count 2
% @answer-set { p, q(p) }
% @answer-set { q(#sup) }

{p}. q(M):-M=#min{p:p}.