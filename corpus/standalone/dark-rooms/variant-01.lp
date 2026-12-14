% The dark rooms, shown as terms of their own.
% @expect sat
% @count 3
% @answer-set { dark(hall) }
% @answer-set { dark(kitchen) }
% @answer-set { dark(cellar) }
%
% Origin: constructed.
% Scale:  fixed, at three rooms.
% Known:  by argument and by the definition.
%
% Three rooms, of which exactly two are lit: three answer sets, one for each
% room left dark. #show. shows no atom; #show dark(R) : ... shows the term
% dark(R) for each room R that is not lit, a term that is no atom of the
% program. So each answer set shows one term, the dark room, and nothing else.
% Without #show. every atom would be shown beside it.

% room(R): R is a room.
room(hall; kitchen; cellar).

% lit(R): room R is lit. Exactly two rooms are.
2 { lit(R) : room(R) } 2.

% Show no atom, and the term dark(R) for each room that is not lit.
#show.
#show dark(R) : room(R), not lit(R).
