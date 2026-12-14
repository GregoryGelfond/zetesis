% Perfect numbers up to n.
% @expect sat
% @count 1
% @query yes { perfect(X) } = { 6, 28 }
%
% Origin: written.
% Scale:  n, the largest number tested. The perfect numbers are those of
%         n = 30.
% Known:  by the definition.
% Source: a problem of the Guerin repository. The encoding is written anew.
%
% A number is perfect if it is the sum of the numbers that divide it and are
% less than it: 6 = 1 + 2 + 3, and 28 = 1 + 2 + 4 + 7 + 14.

#const n = 30.

% divides(D,N): D divides N and is less than N.
divides(D, N) :- N = 1 .. n, D = 1 .. N - 1, N \ D = 0.

% perfect(N): N is the sum of the numbers that divide it and are less than it.
perfect(N) :- N = 1 .. n, N = #sum{ D : divides(D,N) }.

#show perfect/1.
