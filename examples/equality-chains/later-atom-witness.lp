% Equality-chain binds.
% SPDX-License-Identifier: MIT
% Copyright (c) 2026 Gregory Gelfond

aw(w1,n1). aw(w2,n2). rw(w1,r1).
p(N,W) :- aw(V1,N), V1 = W, rw(W,_).
