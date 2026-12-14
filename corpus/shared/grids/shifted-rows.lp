% A filled sudoku grid.
%
% Each row is the row before it shifted by three cells, and by one more where a
% band of three rows ends, which keeps the rows, the columns and the boxes free
% of repeats. The grid has no size to set.
%
% Provides:
%   filled(R,C,V)   "in the grid the cell in row R and column C holds V."

filled(R, C, ((R-1)*3+(R-1)/3+(C-1))\9+1) :- R = 1 .. 9, C = 1 .. 9.
