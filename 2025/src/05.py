import sys
import bisect

def read() -> list[tuple[int, int]]:
    result = []
    for line in sys.stdin:
        if not line.strip():
            break
        a, b = map(int, line.split('-'))
        result.append((a, 1))
        result.append((b+1, -1))
    result.sort()
    cur = 0
    for i, (v, delta) in enumerate(result):
        cur += delta
        result[i] = (v, cur)
    return result

data = read()
part1 = 0
for line in sys.stdin:
    if not line.strip():
        break
    x = int(line)
    i = bisect.bisect(data, (x, 1))
    part1 += i != 0 and data[i-1][1] > 0
part2 = 0
prev = 0, False
for v, cnt in data:
    if not prev[1] and cnt:
        prev = v, True
    elif prev[1] and not cnt:
        part2 += v - prev[0]
        prev = 0, False
print(part1)
print(part2)
