def flood(garden, x, y):
    q = [(x, y)]
    visited = set(q)
    circ = 0
    v = garden[x][y]
    while q:
        x, y = q.pop()
        for i, j in [(x+1, y), (x-1, y), (x, y+1), (x, y-1)]:
            if (i, j) in visited:
                continue
            if 0 <= i < len(garden) and 0 <= j < len(garden[0]) and garden[i][j] == v:
                q.append((i, j))
                visited.add((i, j))
            else:
                circ += 1
    return visited, circ

def calc_corners(area):
    minrow, maxrow = min(area)[0], max(area)[0]
    mincol, maxcol = min(area, key=lambda x: x[1])[1], max(area, key=lambda x: x[1])[1]
    sides = 0
    for row in range(minrow-1, maxrow+2):
        for col in range(mincol-1, maxcol+2):
            in_score = [(x, y) in area for x in range(row, row+2) for y in range(col, col+2)]
            # outside or inside corner
            # XX   OO
            # XO   XO
            sides += sum(in_score) in (1, 3)
            # Two touching corners
            # XO   OX
            # OX   XO
            sides += (in_score[0] == in_score[3] != in_score[1] == in_score[2])*2
    return sides

def main():
    garden = list(map(str.strip, open(0)))
    visited = set()
    part1 = 0
    part2 = 0
    for i in range(len(garden)):
        for j in range(len(garden[0])):
            if (i, j) in visited:
                continue
            vis, circ = flood(garden, i, j)
            visited |= vis
            part1 += len(vis) * circ
            part2 += len(vis) * calc_corners(vis)
    print(part1)
    print(part2)
main()
