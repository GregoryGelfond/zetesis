% Prime Sieve
% @expect sat
% @count  1
% @query yes { prime(X) } = {2, 3, 5, 7}
%
% Origin: written.
% Scale:  n, the largest number tested. The primes are those of n = 10.
% Known:  by the definition.
% Source: kr-domains.
%
% Computes the prime numbers up to a given limit using the Sieve of
% Eratosthenes.

#const n = 10.

% A positive integer N is a composite number if N has integer divisors other
% than 1 and itself.
composite(N) :- N = 1 .. n, I = 2 .. N - 1, N \ I = 0.

% A positive integer N is prime if N has no integer divisors other than 1
% and itself.
prime(N) :- N = 2 .. n, not composite(N).

#show prime/1.
