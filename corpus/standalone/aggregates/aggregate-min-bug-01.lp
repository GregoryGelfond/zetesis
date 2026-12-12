% A #min assignment over a fact and a choice of facts.
% @expect sat
% @count 4
% @answer-set { a(20), a(50), a(60), output(20) }
% @answer-set { a(20), a(50), output(20) }
% @answer-set { a(50), a(60), output(50) }
% @answer-set { a(50), output(50) }

a(50).{ a(20) ; a(60) }.output(X) :- X = #min { C : a(C) }.