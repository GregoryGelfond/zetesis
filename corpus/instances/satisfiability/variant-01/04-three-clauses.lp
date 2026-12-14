% Scenario 04: Three clauses over three variables.
% @expect sat
% @count 2
%
% Origin: written.
% Scale:  fixed, at 3 variables and 3 clauses.
% Known:  by the definition.
%
% The first or the second variable holds; the first brings the third, and the
% second excludes it. So either the first and the third hold, or the second
% alone.

#include "../../../domains/satisfiability/variant-01.lp".

clause(1, 1; 1, 2).
clause(2, -1; 2, 3).
clause(3, -2; 3, -3).
