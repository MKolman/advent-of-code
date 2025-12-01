def flood(hills, start):
    q = [start]
    vis = set(start)
    result = 0
    while q:
        i, j = q.pop()
        for x, y in [(i+1, j), (i-1, j), (i, j+1), (i, j-1)]:
            if 0 <= x < len(hills) and 0 <= y < len(hills[0]) and (x, y) not in vis and hills[i][j] + 1 == hills[x][y]:
                q.append((x, y))
                vis.add((x, y))
                result += hills[x][y] == 9
    return result

def fill(hills, score):
    for C in range(8, -1, -1):
        for i, line in enumerate(hills):
            for j, c in enumerate(line):
                if c != C:
                    continue
                for x, y in [(i+1, j), (i-1, j), (i, j+1), (i, j-1)]:
                    if 0 <= x < len(hills) and 0 <= y < len(hills[0]) and c + 1 == hills[x][y]:
                        score[i][j] += score[x][y]

                        
hills = [list(map(int, line.strip())) for line in open(0)]
part1 = sum(flood(hills, (row, col)) for row, line in enumerate(hills) for col, c in enumerate(line) if c == 0)
part2_score = [[int(c == 9) for c in line] for line in hills]

fill(hills, part2_score)
part2 = [part2_score[row][col] for row, line in enumerate(hills) for col, c in enumerate(line) if c == 0]
print(part1)
print(sum(part2))
