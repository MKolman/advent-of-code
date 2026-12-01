import heapq
from collections import defaultdict as dd
def dist(a, b):
    return sum((x - y) ** 2 for x, y in zip(a, b))
*xyz, = map(lambda x: list(map(int, x.split(','))), open(0))
heap = [(dist(xyz[i], xyz[j]), i, j) for i in range(len(xyz)) for j in range(i + 1, len(xyz))]

heapq.heapify(heap)
circuits: dd[int, set] = dd(set)
last_it = 10 if len(xyz) < 100 else 1000
part1 = part2 = None
for it in range(len(heap)):
    if it == last_it:
        uniq = list(set(tuple(sorted(c)) for c in circuits.values()))
        uniq.sort(key=len, reverse=True)
        part1 = len(uniq[0]) * len(uniq[1]) * len(uniq[2])

    d, i, j = heapq.heappop(heap)
    a, b = circuits[i], circuits[j]
    if a is b:
        continue
    if len(a) < len(b):
        a, b = b, a
    a |= b
    a.add(i)
    a.add(j)
    if len(a) == len(xyz):
        part2 = xyz[i][0] * xyz[j][0]
        break
    circuits[i] = circuits[j] = a
    for k in b:
        circuits[k] = a

print(part1)
print(part2)
