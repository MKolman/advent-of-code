def read_map() -> list[list[bool]]:
    result = []
    for line in open(0):
        if not line.strip():
            continue
        result.append([c == '@' for c in line.strip()])
    return result
def count_neighbours(grid: list[list[bool]]) -> tuple[dict[tuple[int, int], int], list[tuple[int, int]]]:
    result: dict[tuple[int, int], int] = {}
    stack: list[tuple[int, int]] = []
    for i, line in enumerate(grid):
        for j, cell in enumerate(line):
            if not cell:
                continue
            cnt = 0
            for a in (i-1, i, i+1):
                for b in (j-1, j, j+1):
                    cnt += 0 <= a < len(grid) and 0 <= b < len(line) and grid[a][b]
            result[(i, j)] = cnt - 1
            if cnt <= 4:
                stack.append((i, j))
    return result, stack
grip = read_map()
counts, stack = count_neighbours(grip)
part1 = len(stack)
visited = set(stack)
while stack:
    i, j = stack.pop()
    for a in (i-1, i, i+1):
        for b in (j-1, j, j+1):
            if (a, b) in counts and (a, b) not in visited:
                counts[(a, b)] -= 1
                if counts[(a, b)] < 4:
                    visited.add((a, b))
                    stack.append((a, b))

print(part1)
print(len(visited))