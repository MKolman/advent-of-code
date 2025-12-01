from collections import defaultdict as dd
from math import gcd
def simplify_vector(v):
    if v.real == 0:
        return 1j
    if v.imag == 0:
        return 1
    return v / gcd(int(v.real), int(v.imag))
    
nodes = dd(list)
H = W = 0
for row, line in enumerate(open(0)):
    line = line.strip()
    W = len(line)
    H += 1
    for col, c in enumerate(line):
        if c == '.':
            continue
        nodes[c].append(row + col * 1j)
is_in = lambda n: 0 <= n.real < H and 0 <= n.imag < W
antinodes1 = set()
antinodes2 = set()
for nodes in nodes.values():
    for i, n1 in enumerate(nodes):
        for n2 in nodes[:i]:
            d = n2 - n1
            if is_in(n1-d):
                antinodes1.add(n1 - d)
            if is_in(n2+d):
                antinodes1.add(n2 + d)
            x = n1
            while is_in(x):
                antinodes2.add(x)
                x += d
            x = n1
            while is_in(x):
                antinodes2.add(x)
                x -= d

print(len(antinodes1))
print(len(antinodes2))
