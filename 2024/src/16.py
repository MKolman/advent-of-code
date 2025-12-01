import heapq
def read_map():
    path = set()
    walls = set()
    start = None
    end = None
    for row, line in enumerate(open(0)):
        for col, c in enumerate(line.strip()):
            v = row + col * 1j
            match c:
                case '.':
                    path.add(v)
                case '#':
                    walls.add(v)
                case 'S':
                    path.add(v)
                    start = v
                case 'E':
                    path.add(v)
                    end = v
    return path, walls, start, end

class qItem(tuple):
    def __lt__(self, other):
        return self[0] < other[0]

def dijkstra(path, start):
    q = [qItem((0, start, 1j, (None, None)))]
    vis = dict()    
    while q:
        cost, v, step, prev = heapq.heappop(q)
        if (v, step) in vis and (vis[(v, step)][0] < cost or prev in vis[(v, step)][1]):
            continue
        if (v, step) not in vis:
            vis[(v, step)] = cost, set()
        vis[(v, step)][1].add(prev)
        if v + step in path and (v + step, step) not in vis:
            heapq.heappush(q, qItem((cost + 1, v + step, step, (v, step))))
        if (v, step * 1j) not in vis and (v + step * 1j) in path:
            heapq.heappush(q, qItem((cost + 1000, v, step * 1j, (v, step))))
        if (v, -step * 1j) not in vis and (v - step * 1j) in path:
            heapq.heappush(q, qItem((cost + 1000, v, -step * 1j, (v, step))))
    return vis

def part2(solved, end, part1):
    q = {(end, step) for step in [1j, 1, -1j, -1] if solved.get((end, step), (float('inf'),))[0] == part1}
    result = set()
    while q:
        prev = q.pop()
        result.add(prev[0])
        if prev != (None, None):
            q.update(solved[prev][1])
    return result
    

path, walls, start, end = read_map()
solved = dijkstra(path, start)
print(*[solved.get((end, step)) for step in [1j, 1, -1, 1j, -1]], sep='\n')
part1 = min(solved.get((end, step), (float('inf'),))[0] for step in [1j, 1, -1j, -1])
print(part1)
print(len(part2(solved, end, part1))-1)