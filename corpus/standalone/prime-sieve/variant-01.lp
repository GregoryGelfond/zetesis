% Declarative divisibility sieve: display every prime at most n.
% @expect sat
% @count 1
% @answer-set { prime(11), prime(13), prime(17), prime(19), prime(2), prime(23), prime(29), prime(3), prime(5), prime(7) }
% @note Declarative divisibility sieve with one answer set: n=30 -> 10 primes, n=100 -> 25, n=300 -> 62.
% @note The default witness is the complete prime display; larger sizes exercise positive variable-divisor arithmetic joins.
%
% A composite has a divisor strictly between one and itself. The positive
% domain keeps the variable divisor nonzero; increasing n scales the join.

#const n = 30.

candidate(2..n).
composite(N) :- candidate(N), candidate(D), D < N, N \ D = 0.
prime(N) :- candidate(N), not composite(N).

#show prime/1.
