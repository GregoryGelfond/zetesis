% Instance 01: A minimum-cost vertex cover of the sparse graph of 60
% vertices, with the vertex costs of Vaelii's test. It states the same
% problem as standalone/vertex-cover/ground-60.lp, which is that test's
% ground program.
% @expect sat
% @cost { 149 }
% @count optimal 1
% @optimal { chosen(1), chosen(2), chosen(4), chosen(5), chosen(6), chosen(7), chosen(8), chosen(9), chosen(10), chosen(15), chosen(18), chosen(19), chosen(20), chosen(22), chosen(25), chosen(28), chosen(30), chosen(32), chosen(33), chosen(34), chosen(35), chosen(36), chosen(37), chosen(40), chosen(42), chosen(43), chosen(44), chosen(46), chosen(47), chosen(48), chosen(49), chosen(50), chosen(52), chosen(53), chosen(54), chosen(55), chosen(56), chosen(58), chosen(59) }

#include "../../../domains/vertex-cover/variant-03.lp".
#include "../../../shared/graphs/sparse-60.lp".

cost(
    1,8; 2,3; 3,7; 4,5; 5,2; 6,2; 7,2; 8,6;
    9,1; 10,7; 11,4; 12,7; 13,4; 14,8; 15,2; 16,5;
    17,7; 18,1; 19,1; 20,1; 21,8; 22,3; 23,1; 24,8;
    25,9; 26,6; 27,7; 28,8; 29,4; 30,6; 31,7; 32,1;
    33,8; 34,1; 35,1; 36,3; 37,8; 38,4; 39,7; 40,6;
    41,9; 42,6; 43,4; 44,1; 45,5; 46,5; 47,8; 48,1;
    49,2; 50,1; 51,7; 52,4; 53,4; 54,9; 55,2; 56,2;
    57,7; 58,4; 59,1; 60,1
).
