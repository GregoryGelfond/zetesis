% Instance 02: A minimum-cost vertex cover of the sparse graph of 90
% vertices, with the vertex costs of Vaelii's test. It states the same
% problem as standalone/vertex-cover/ground-90.lp, which is that test's
% ground program.
%
% clingo 5.8.3 needs about fifteen seconds to prove the optimum, so elenctic
% needs more than its default time for a search (--max-seconds 120).
%
% @expect sat
% @cost { 260 }
% @count optimal 1
% @optimal { chosen(2), chosen(3), chosen(4), chosen(5), chosen(6), chosen(7), chosen(8), chosen(9), chosen(12), chosen(15), chosen(16), chosen(18), chosen(19), chosen(20), chosen(23), chosen(25), chosen(26), chosen(29), chosen(30), chosen(32), chosen(33), chosen(34), chosen(35), chosen(36), chosen(37), chosen(38), chosen(39), chosen(40), chosen(42), chosen(43), chosen(44), chosen(45), chosen(46), chosen(48), chosen(49), chosen(50), chosen(51), chosen(52), chosen(53), chosen(54), chosen(55), chosen(57), chosen(58), chosen(59), chosen(60), chosen(61), chosen(62), chosen(63), chosen(64), chosen(66), chosen(68), chosen(69), chosen(70), chosen(73), chosen(74), chosen(75), chosen(76), chosen(78), chosen(82), chosen(84), chosen(85), chosen(86), chosen(87), chosen(88), chosen(89), chosen(90) }

#include "../../../domains/vertex-cover/variant-01.lp".
#include "../../../shared/graphs/sparse-90.lp".

cost(
    1,8; 2,3; 3,7; 4,5; 5,2; 6,2; 7,2; 8,6;
    9,1; 10,7; 11,4; 12,7; 13,4; 14,8; 15,2; 16,5;
    17,7; 18,1; 19,1; 20,1; 21,8; 22,3; 23,1; 24,8;
    25,9; 26,6; 27,7; 28,8; 29,4; 30,6; 31,7; 32,1;
    33,8; 34,1; 35,1; 36,3; 37,8; 38,4; 39,7; 40,6;
    41,9; 42,6; 43,4; 44,1; 45,5; 46,5; 47,8; 48,1;
    49,2; 50,1; 51,7; 52,4; 53,4; 54,9; 55,2; 56,2;
    57,7; 58,4; 59,1; 60,1; 61,5; 62,1; 63,1; 64,2;
    65,9; 66,4; 67,9; 68,5; 69,6; 70,6; 71,8; 72,7;
    73,4; 74,2; 75,3; 76,1; 77,7; 78,2; 79,8; 80,6;
    81,2; 82,7; 83,4; 84,2; 85,8; 86,6; 87,5; 88,4;
    89,3; 90,9
).
