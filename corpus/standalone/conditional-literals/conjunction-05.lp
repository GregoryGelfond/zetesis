% Two rules, each with a conditional literal on the other's head.
% @expect sat
% @count 2
% @answer-set { p }
% @answer-set { q }

p :- p:q.
q :- q:p.
