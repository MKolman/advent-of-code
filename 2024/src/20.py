from heapq import heappop, heappush
def read():
    start = end = None
    field = set()
    for row, line in enumerate(open(0)):
        for col, c in enumerate(line.strip()):
            coor = col + row * 1j
            if c == 'S':
                start = coor
            if c == 'E':
                end = coor
            if c != '#':
                field.add(coor)
    return field, start, end

class OneTup(tuple):
    def __lt__(self, o):
        return self[0] < o[0]
    
def dist_from_point(field, point):
    q = [OneTup((0, point))]

    vis = dict()
    while q:
        t, loc = heappop(q)
        if loc in vis:
            continue
        vis[loc] = t
        for nei in [loc + 1, loc - 1, loc + 1j, loc - 1j]:
            if nei in field and nei not in vis:
                heappush(q, OneTup((t+1, nei)))
    return vis

def count_cheats(dist_from_start, dist_to_end, time_limit):
    part1 = part2 = 0
    for p, t in dist_from_start.items():
        for d in [2, -2, 2j, -2j, 1+1j, -1+1j, 1-1j, -1-1j]:
            if t + dist_to_end.get(p+d, float('inf')) + 2 <= time_limit:
                part1 += 1
        for x in nei(p):
            if t + dist_to_end.get(x, float('inf')) + abs(p.real-x.real) + abs(p.imag - x.imag) <= time_limit:
                part2 += 1

    return part1, part2

def nei(p, depth=20):
    total = {p}
    layer = {p}
    for i in range(20):
        new_layer = set()
        for p in layer:
            for d in [1, -1, 1j, -1j]:
                if p+d not in total:
                    new_layer.add(p+d)
                    total.add(p+d)
        layer = new_layer
    return total

def prn(field, sc):
    assert not (field & sc)
    maxx = max(x.real for x in field)
    maxy = max(x.imag for x in field)
    for row in range(int(maxx)+2):
        for col in range(int(maxy)+2):
            coor = col + row * 1j
            if coor in field:
                print('.', end='')
            elif coor in sc:
                print('X', end='')
            else:
                print('#', end='')
        print()


field, start, end = read()

dist_from_start = dist_from_point(field, start)
dist_to_end = dist_from_point(field, end)
original_time = dist_from_start[end]
part1, part2 = count_cheats(dist_from_start, dist_to_end, original_time-100)
print(part1)
print(part2)
# assert 1024262 < part2 < 3354574