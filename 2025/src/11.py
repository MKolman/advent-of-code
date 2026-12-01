from collections import defaultdict as dd
def read():
    result = {}
    for line in open(0):
        f, *t = line.strip().split()
        result[f[:-1]] = t
    return result

def part1(graph, start='you', memo=None):
    if start == 'out':
        return 1
    if memo is None:
        memo = {}
    if start in memo:
        return memo[start]
    total = 0
    for neighbor in graph[start]:
        total += part1(graph, neighbor, memo)
    memo[start] = total
    return total

def part2(graph, start='svr', dac=False, fft=False, memo=None):
    if start == 'out':
        return dac and fft
    if memo is None:
        memo = {}
    memokey = (start, dac, fft)
    if memokey in memo:
        return memo[memokey]
    total = 0
    dac = dac or start == 'dac'
    fft = fft or start == 'fft'
    for neighbor in graph[start]:
        total += part2(graph, neighbor, dac, fft, memo)
    memo[memokey] = total
    return total

graph = read()
# print(part1(graph))
print(part2(graph))