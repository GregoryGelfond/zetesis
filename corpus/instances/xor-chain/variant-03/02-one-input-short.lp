% Scenario 02: One chain an input short.
% @expect sat
% @count 16
% @cautious { on(5) }
% @brave { on(1), on(2), on(3), on(4), on(5) }
%
% Origin: constructed.
% Scale:  n, the number of inputs. The count, 2 to the n - 1, the input that
%         every answer set has on and the inputs that some answer set has on
%         are those of n = 5.
% Known:  by argument and by the definition.
% Rests on: instances/xor-chain/variant-01/02-one-input-short.lp.
%
% The case of scenario 02 of variant-01.

#include "../../../domains/xor-chain/variant-03.lp".
#include "../../../shared/chains/one-input-short.lp".

#const n = 5.
