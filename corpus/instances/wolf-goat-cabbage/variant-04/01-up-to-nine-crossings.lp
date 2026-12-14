% Scenario 01: The least horizon, up to nine crossings.
% @expect sat
% @cost { 7 }
% @count optimal 2
% @answer-set optimal { occurs_at(ferry(goat),0), occurs_at(cross,1),
%                       occurs_at(ferry(wolf),2), occurs_at(ferry(goat),3),
%                       occurs_at(ferry(cabbage),4), occurs_at(cross,5),
%                       occurs_at(ferry(goat),6),
%                       horizon(7) }
% @answer-set optimal { occurs_at(ferry(goat),0), occurs_at(cross,1),
%                       occurs_at(ferry(cabbage),2), occurs_at(ferry(goat),3),
%                       occurs_at(ferry(wolf),4), occurs_at(cross,5),
%                       occurs_at(ferry(goat),6),
%                       horizon(7) }
% @count 22
%
% Origin: written.
% Scale:  fixed, at a limit of 9 crossings.
% Known:  by clingo alone.
%
% The least horizon with a plan is seven, and within it are the two plans of
% scenario 01 of variant-02. In all there are 22 answer sets: those two at a
% horizon of seven and again at eight, and eighteen at nine.

#include "../../../domains/wolf-goat-cabbage/variant-04.lp".

limit(9).
