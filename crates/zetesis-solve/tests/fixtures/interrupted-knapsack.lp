% Copyright (c) 2026 Gregory Gelfond
% SPDX-License-Identifier: MIT
%
% 0/1 knapsack, thirty strongly correlated items. The empty packing is a
% stable model, so a verified incumbent exists once the first model is
% scored. Half the total weight as capacity leaves the optimality proof
% in a large feasible region.

item(1..30).
weight(1,21). value(1,26).
weight(2,22). value(2,27).
weight(3,23). value(3,28).
weight(4,24). value(4,29).
weight(5,25). value(5,30).
weight(6,26). value(6,31).
weight(7,27). value(7,32).
weight(8,28). value(8,33).
weight(9,29). value(9,34).
weight(10,20). value(10,25).
weight(11,21). value(11,26).
weight(12,22). value(12,27).
weight(13,23). value(13,28).
weight(14,24). value(14,29).
weight(15,25). value(15,30).
weight(16,26). value(16,31).
weight(17,27). value(17,32).
weight(18,28). value(18,33).
weight(19,29). value(19,34).
weight(20,20). value(20,25).
weight(21,21). value(21,26).
weight(22,22). value(22,27).
weight(23,23). value(23,28).
weight(24,24). value(24,29).
weight(25,25). value(25,30).
weight(26,26). value(26,31).
weight(27,27). value(27,32).
weight(28,28). value(28,33).
weight(29,29). value(29,34).
weight(30,20). value(30,25).
{ pack(I) : item(I) }.
:- #sum { W,I : pack(I), weight(I,W) } > 367.
#maximize { V,I : pack(I), value(I,V) }.
