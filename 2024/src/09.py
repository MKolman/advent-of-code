from collections import defaultdict as dd

*sections, = map(int, input())
if len(sections) % 2 == 0:
    sections.pop()
def checksum(disk):
    start = 0
    end = len(disk)-1
    checksum = 0
    while start <= end:
        if disk[end] is None:
            end -= 1
            continue
        if disk[start] is None:
            disk[start] = disk[end]
            end -= 1
        checksum += start * disk[start]
        start += 1
    return checksum

def checksum2(disk):
    return sum(i*v for i,v in enumerate(disk) if v)


def part1(sections):
    disk = [None] * sum(sections)
    idx = 0
    for i, s in enumerate(sections):
        if i % 2 == 0:
            disk[idx:idx + s] = [i//2] * s
        idx += s
    return checksum(disk)
def part2(sections):
    disk = [None] * sum(sections)
    sections_by_len = dd(list)
    idx = 0
    for i, s in enumerate(sections):
        if i % 2 == 0:
            for l in range(s, 10):
                sections_by_len[l].append((i//2, idx, s))
        idx += s

    idx = 0
    used = set()
    for i, s in enumerate(sections):
        if i % 2 == 0:
            if i//2 not in used:
                disk[idx:idx + s] = [i//2] * s
            idx += s
            continue
        while s and sections_by_len[s]:
            j, start, size = sections_by_len[s].pop()
            if j in used or start < idx:
                continue
            disk[idx:idx + size] = [j] * size
            used.add(j)
            idx += size
            s -= size
        idx += s
    val = checksum2(disk)
    return val
    

print(part1(sections))
print(part2(sections))


"""
00...111...2...333.44.5555.6666.777.888899
0099.111...2...333.44.5555.6666.777.8888..
0099.1117772...333.44.5555.6666.....8888..
0099.111777244.333....5555.6666.....8888..
00992111777.44.333....5555.6666.....8888..
00992111777.44.333....5555.6666.....8888..
"""