% Exact Vaelii test program: higher-minimize-priority-dominates
% @expect sat
% @count optimal 1
% @cost { 0 1 }
%
% vaelii/vaelii test/vaelii/asp_aspif_test.clj @ 03c728ce8a66
{ a }.
{ b }.
:- a, b.
:- not a, not b.
#minimize { 1@5,1 : a }.
#minimize { 1@1,2 : b }.
