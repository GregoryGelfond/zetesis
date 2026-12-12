% Enumerate all subsets of distinct positive weights 1..n whose sum is n.
% @expect sat
% @count 15
% @answer-set { selected(1), selected(11) }
% @answer-set { selected(1), selected(2), selected(3), selected(6) }
% @answer-set { selected(1), selected(2), selected(4), selected(5) }
% @answer-set { selected(1), selected(2), selected(9) }
% @answer-set { selected(1), selected(3), selected(8) }
% @answer-set { selected(1), selected(4), selected(7) }
% @answer-set { selected(1), selected(5), selected(6) }
% @answer-set { selected(10), selected(2) }
% @answer-set { selected(12) }
% @answer-set { selected(2), selected(3), selected(7) }
% @answer-set { selected(2), selected(4), selected(6) }
% @answer-set { selected(3), selected(4), selected(5) }
% @answer-set { selected(3), selected(9) }
% @answer-set { selected(4), selected(8) }
% @answer-set { selected(5), selected(7) }
% @note Distinct positive weights 1..n summing to n: n=12 -> 15 answer sets, n=20 -> 64, n=30 -> 296.
% @note All default selected subsets are recorded; maintained sizes bound output while retaining complete weighted-choice enumeration.
%
% Each item has its own identity and a weight equal to that identity. Including
% the item in the aggregate tuple makes the contribution identity explicit.

#const n = 12.

item(1..n).
{ selected(I) : item(I) }.
:- #sum { I, I : selected(I) } != n.

#show selected/1.
