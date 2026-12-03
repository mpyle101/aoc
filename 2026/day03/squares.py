import math

def enumerate_squares(pivot, max_length):
    pr, pc = pivot
    squares = []

    for a in range(max_length + 1):
        for b in range(max_length + 1):

            if a == 0 and b == 0:
                continue

            if b == 0:
                continue

            length = math.sqrt(a*a + b*b)

            if length > max_length:
                continue

            corners = (
                (pr, pc),
                (pr + a, pc + b),
                (pr + a + b, pc + b - a),
                (pr + b, pc - a)
            )

            squares.append({
                "side_length": length,
                "corners": corners
            })

    return squares

squares = enumerate_squares((1, 4), 5)
for square in squares:
    print(square)
