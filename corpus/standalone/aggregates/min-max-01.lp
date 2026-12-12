% Recursive #min and #max with !=.
% @expect sat
% @count 2
% @answer-set { a }
% @answer-set { b }

a :- #min { 1:a; 2:b } != 2.
b :- #max { 1:a; 2:b } != 1.
