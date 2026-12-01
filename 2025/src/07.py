from collections import defaultdict as dd
first, *grid = open(0)
beams = dd(int, {first.index('S'): 1})
part1 = 0
for l in grid:
    new_beams: dd[int, int] = dd(int)
    for b, v in beams.items():
        if l[b] == '^':
            part1 += 1
            new_beams[b+1] += v
            new_beams[b-1] += v
        else:
            new_beams[b] += v
    beams = new_beams
print(part1)
print(sum(beams.values()))

