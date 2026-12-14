% Scenario 05: Pairs that rest on each other do not hold.
% @expect sat
% @count 2
% @answer-set { kept(a,b), kept(b,c) }
% @answer-set { kept(a,b), kept(b,a), kept(b,c) }
%
% Origin: constructed.
% Scale:  fixed, at 3 vertices and 3 edges.
% Known:  by argument and by the definition.
% Rests on: instances/transitive-closure/variant-03/05-pairs-that-rest-on-each-other.lp.
%
% The case of scenario 05 of variant-03, for the encoding path by path. The
% answer sets are the same; the encoding says why.
%
% Keep the cycle, the two edges between a and b, and not the edge to c. Then
% nothing gives the pair (a,c) or the pair (b,c) but the recursive rule, and
% each instance of it for one of them has one of the two in its body: (a,c)
% follows from (a,a) and (a,c), or from (a,b) and (b,c). No step gives
% either pair first. A pair that follows only from itself does not hold in
% an answer set, so neither pair holds, and this set is no answer. A solver
% that lets pairs hold each other up takes it for one. In this form of the
% rule a pair can rest on itself with no kept edge at all, so such a solver
% takes every set of kept edges for an answer, the empty set too.

#include "../../../domains/transitive-closure/variant-04.lp".

edge(a, b, 1; b, a, 1; b, c, 1).
wanted(a, c).
