% Equality-chain binds.
% SPDX-License-Identifier: MIT
% Copyright (c) 2026 Gregory Gelfond

aw(1,10). aw(2,20). rw(1,11). rw(3,30).
p(N,R,W) :- aw(V1,N), rw(V2,R), V1 = W, V2 = W.
