import re

xy_re = re.compile(r"X[=+](\d+), Y[=+](\d+)")


def parse_xy(line):
    return map(int, xy_re.search(line).groups())


def are_colinear(a, b):
    return a[0] * b[1] == a[1] * b[0]


def dot(a, b):
    return a[0] * b[0] + a[1] * b[1]


def solve_basis(a, b, t):
    Bstevec = dot(t, b) * dot(a, a) - dot(t, a) * dot(a, b)
    Bimenovalec = dot(b, b) * dot(a, a) - dot(a, b) ** 2
    if Bstevec % Bimenovalec:
        return 0
    B = Bstevec // Bimenovalec
    Astevec = dot(t, a) - B * dot(a, b)
    Aimenovalec = dot(a, a)
    if Astevec % Aimenovalec:
        return 0
    return 3 * Astevec // Aimenovalec + B


stdin = list(open(0))
part2_shift = 10000000000000
part1 = part2 = 0
for i in range(0, len(stdin), 4):
    ax, ay = parse_xy(stdin[i])
    bx, by = parse_xy(stdin[i + 1])
    x, y = parse_xy(stdin[i + 2])
    assert not are_colinear((ax, ay), (bx, by))
    part1 += solve_basis((ax, ay), (bx, by), (x, y))
    part2 += solve_basis((ax, ay), (bx, by), (part2_shift + x, part2_shift + y))

print(part1)
print(part2)
