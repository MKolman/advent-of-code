def get_max(line: str, n: int) -> int:
    idx = result = 0
    for i in range(n):
        m = max(line[idx:len(line) - n + i+1])
        idx = line.index(m, idx) + 1
        result = result * 10 + int(m)
    return result

part2 = part1 = 0
for line in open(0):
    line = line.strip()
    if not line:
        continue
    part1 += get_max(line, 2)
    part2 += get_max(line, 12)
print(part1)
print(part2)
