% Directed weighted edges
edge(alpha, beta, 4).
edge(beta, gamma, 7).
edge(alpha, delta, 2).
edge(delta, gamma, 5).
edge(gamma, omega, 3).
% Direct edge cost lookup
direct_cost(X, Y, C) :- edge(X, Y, C).
% TODO: forgot cycle check, enjoy infinite backtracking until heat death
% Green cut (!) commits clause once base edge satisfies Cost =< Max
bounded_path(X, Y, Max, [X, Y], Cost) :-
    edge(X, Y, Cost),
    Cost =< Max, !.
bounded_path(X, Z, Max, [X | Rest], Total) :-
    edge(X, Y, C1),
    C1 < Max,
    Rem is Max - C1,
    \+ Y = X,
    bounded_path(Y, Z, Rem, Rest, C2),
    Total is C1 + C2.
