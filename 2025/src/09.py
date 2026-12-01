from matplotlib import pyplot as plt
seats = [list(map(int, l.split(','))) for l in open(0)]
def part1(seats):
    return max((abs(x - a)+1) * (abs(y - b)+1) for i, (x, y) in enumerate(seats) for a, b in seats[i + 1:])
def part2(seats):
    size = max(max(x, y) for x, y in seats) + 1
    vert = [[] for _ in range(size)]
    hori = [[] for _ in range(size)]
    for (x, y), (a, b) in zip(seats, seats[1:] + seats[:1]):
        if x == a:
            for j in range(min(y, b), max(y, b)+1):
                hori[j].append(x)
        elif y == b:
            for i in range(min(x, a), max(x, a)+1):
                vert[i].append(y)
        else:
            raise ValueError("Non axis-aligned line segment")
    for i, line in enumerate(vert):
        line.sort()
        print(f"vert[{i}] = {line}")
    for i, line in enumerate(hori):
        line.sort()
        print(f"hori[{i}] = {line}")
    print("ready")
    result = 0
    best_rect = None
    for i, (x, y) in enumerate(seats):
        for j, (a, b) in enumerate(seats[:i]):
            x, a = sorted((x, a))
            y, b = sorted((y, b))
            inter = any(x < v < a for v in hori[y]), any(x < h < b for h in hori[b]), any(y < v < b for v in vert[a]), any(y < v < b for v in vert[x])
            area = (a - x + 1) * (b - y + 1)
            print(f"Checking {i=} {j=} {area=}: {seats[i]} to {seats[j]}: intersections {inter}")
            if i == 6 and j == 4:
                print(f"  {hori[y]=},\n  {hori[b]=},\n  {vert[a]=},\n  {vert[x]=}")
            if any(inter):
                continue
            area = (a - x + 1) * (b - y + 1)
            if result < area:
                print(f"New best area {area} at {seats[i]} to {seats[j]}")
                best_rect = seats[i] + seats[j]
                result = area
    return result, best_rect

    
print(part1(seats))
p2, (x, y, a, b) = part2(seats)
print(p2)
plt.plot(*zip(seats[-1], *seats))
plt.plot([x, a, a, x, x], [y, y, b, b, y], 'r--')
plt.show()
