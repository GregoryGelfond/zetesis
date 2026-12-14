% The pigeonhole problem, each placing once.
%
% The placings of variant-02, each found once. The holes differ only in their
% names, so an axiom fixes which pigeon gets which hole: a hole after the first
% holds a pigeon only if the hole before it holds a lesser one.
%
% Source: zetesis's scalability examples, which follow Vaelii's tests of its
%         ASP backend; variant-02 is the standard encoding, and the axiom is
%         that of graph-coloring/variant-02, for the holes.
%
% Assumed inputs: those of variant-01. The order of the holes' names and of
% the pigeons' names is used.

#include "variant-02.lp".

% Symmetry breaking

% follows(G,H): among the holes, H is the next after G.
follows(G, H) :- hole(G), hole(H), G < H, #count{ F : hole(F), G < F, F < H } = 0.

% A pigeon takes a hole after the first only if a lesser pigeon takes the hole
% before it.
:- in(P, H), follows(G, H), not in(Q, G) : pigeon(Q), Q < P.
