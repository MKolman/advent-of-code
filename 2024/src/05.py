import sys
from collections import defaultdict as dd

def middle_sorted(after, pages):
    pgs = set(pages)
    result = []
    while pgs:
        for p in pgs:
            if not after[p] & pgs:
                result.append(p)
                pgs.remove(p)
                break
        else:
            raise ValueError('Cycle detected')
    # print(pages, result)
    return result[len(result)//2]

after = dd(set)
while line := input():
    a, b = map(int, line.split('|'))
    after[a].add(b)
part1 = part2 = 0
for line in sys.stdin:
    *pages, = map(int, line.split(','))
    seen = set()
    for p in pages:
        if seen & after[p]:
            part2 += middle_sorted(after, pages)
            break
        seen.add(p)
    else:
        part1 += pages[len(pages)//2]
print(part1)
print(part2)
