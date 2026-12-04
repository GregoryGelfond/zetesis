% Equality-chain binds.
% SPDX-License-Identifier: MIT
% Copyright (c) 2026 Gregory Gelfond

aw(w1,n1). aw(w2,n2). rw(w1,r1). rw(w3,r3).
p(N,R,W) :- aw(V1,N), rw(V2,R), V1 = W, V2 = W.
