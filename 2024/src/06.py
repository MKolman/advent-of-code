import sys
def get_map():
    obst = set()
    loc = None
    all_rows = [line.strip() for line in sys.stdin]
    for row, line in enumerate(all_rows):
        for col, c in enumerate(line):
            if c == '#':
                obst.add(row + col * 1j)
            elif c == '^':
                loc = row + col * 1j
    return obst, loc, -1, (len(all_rows), len(all_rows[0]))

def get_visited(obst, loc, way, H, W):
    seen = set()
    seen_with_way = set()
    while 0 <= loc.real < H and 0 <= loc.imag < W:
        seen.add(loc)
        if (loc, way) in seen_with_way:
            return None
        seen_with_way.add((loc, way))
        while loc + way in obst:
            way *= -1j
        loc += way
    return seen

obst, loc, way, (H, W) = get_map()
visited = get_visited(obst, loc, way, H, W)
print(len(visited))
visited.remove(loc)
part2 = 0
for pos in visited:
    obst.add(pos)
    if get_visited(obst, loc, way, H, W) is None:
        part2 += 1
    obst.remove(pos)
print(part2)
