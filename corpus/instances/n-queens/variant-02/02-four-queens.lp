% Scenario 02: Four queens on a board of side 4.
% @expect sat
% @count 2
% @answer-set { queen_at(1,2), queen_at(2,4), queen_at(3,1), queen_at(4,3) }
% @answer-set { queen_at(1,3), queen_at(2,1), queen_at(3,4), queen_at(4,2) }
%
% Origin: constructed.
% Scale:  n, the side of the board. The count is that of n = 4.
% Known:  by argument and by the definition.
%
% Four queens, no two in one row, stand one in each row. A queen in a corner
% of the first row, say column 1, leaves the second row columns 3 and 4. With
% column 3 the third row has no cell. With column 4 the third row takes column
% 2, and the last row has only column 3, next to it on a diagonal. The corner
% of column 4 is the mirror image. So the first queen is in column 2 or 3. In
% column 2 the second row has only column 4, the third only column 1, the last
% column 3; column 3 gives the mirror image. So there are two placings, and
% they are the answer sets of the encoding.

#include "../../../domains/n-queens/variant-02.lp".

#const n = 4.
