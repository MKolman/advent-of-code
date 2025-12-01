from heapq import heappop, heappush
def read():
    return [tuple(map(int, line.split(','))) for line in open(0)]

def part1(corrupted):
    q = [(0, (0, 0))]
    vis = set()
    while q:
        t, (x, y) = heappop(q)
        if x == 70 == y:
            return t
        if (x, y) in vis:
            continue
        vis.add((x, y))
        for dx, dy in [(-1, 0), (1, 0), (0, -1), (0, 1)]:
            nx, ny = x + dx, y + dy
            if nx < 0 or ny < 0 or nx > 70 or ny > 70:
                continue
            if (nx, ny) in corrupted or (nx, ny) in vis:
                continue
            heappush(q, (t + 1, (nx, ny)))

falling = read()
print(part1(set(falling[:1024])))

start = 0
end = len(falling)
while start < end:
    mid = (start + end) // 2
    if part1(set(falling[:mid])) is None:
        end = mid - 1
    else:
        start = mid + 1
assert part1(set(falling[:start])) is not None
assert part1(set(falling[:start+1])) is None
print(*falling[start], sep=',')