% Scenario 01: The shortest plans within nine crossings.
% @expect sat
% @cost { 7 }
% @count optimal 2
% @answer-set optimal { occurs_at(ferry(goat),0), occurs_at(cross,1),
%                       occurs_at(ferry(wolf),2), occurs_at(ferry(goat),3),
%                       occurs_at(ferry(cabbage),4), occurs_at(cross,5),
%                       occurs_at(ferry(goat),6) }
% @answer-set optimal { occurs_at(ferry(goat),0), occurs_at(cross,1),
%                       occurs_at(ferry(cabbage),2), occurs_at(ferry(goat),3),
%                       occurs_at(ferry(wolf),4), occurs_at(cross,5),
%                       occurs_at(ferry(goat),6) }
% @count 18
%
% Origin: written.
% Scale:  fixed, at a horizon of 9 crossings.
% Known:  by clingo alone.
%
% Of the eighteen plans within nine crossings (scenario 03 of variant-02), the
% two of seven are the shortest.

#include "../../../domains/wolf-goat-cabbage/variant-03.lp".

horizon(9).
