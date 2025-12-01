import re
from time import sleep

coors = re.compile(r"p=(\d+),(\d+) v=(-?\d+),(-?\d+)")
def parse(line):
    a, b, x, y = map(int, coors.search(line).groups())
    return (a, b), (x, y)

def walk(p, v, t):
    return (p[0] + t * v[0]) % 101, (p[1] + t * v[1]) % 103

def count(robots):
    quad = [0, 0, 0, 0]
    for (x, y), _ in robots:
        if x == 50 or y == 51:
            continue
        quad[2 * (x < 50) + (y < 51)] += 1
    return quad[0] * quad[1] * quad[2] * quad[3]

def count_largest(robots):
    rbts = {p for p, _ in robots}
    largest = 0
    while rbts:
        q = [rbts.pop()]
        s = 0
        while q:
            x, y = q.pop()
            s += 1
            for nx in range(x-1, x+2):
                for ny in range(y-1, y+2):
                    p = (nx%101, ny%103)
                    if p in rbts:
                        rbts.remove(p)
                        q.append(p)
        largest = max(largest, s)
    return largest

def prn(robots):
    out = [[' '] * 101 for _ in range(103)]
    for (x, y), _ in robots:
        out[y][x] = '#'
    for row in out:
        print(''.join(row))


robots = list(map(parse, open(0)))
print(count([(walk(p, v, 100), v) for p, v in robots]))
for round in range(1000000000):
    robots = [(walk(p, v, 1), v) for p, v in robots]
    if count_largest(robots) > len(robots) // 3:
        print(round+1)
        break
