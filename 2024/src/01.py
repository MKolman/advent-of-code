from collections import Counter
a, b = zip(*map(str.split, open(0)))
a, b = sorted(map(int, a)), sorted(map(int, b))
cnt = Counter(b)
print(sum(abs(x-y) for x, y in zip(a, b)))
print(sum(x * cnt.get(x, 0) for x in a))