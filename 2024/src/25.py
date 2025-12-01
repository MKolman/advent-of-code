def read():
    locks, keys = [], []
    stdin = open(0)
    for line in stdin:
        pic = list(zip(*[next(stdin).strip() for _ in range(5)]))
        if line[0] == '#':
            cnt = locks
        else:
            cnt = keys
        shape = [col.count(line[0]) for col in pic]
        cnt.append(shape)
        next(stdin)
        next(stdin)
    return locks, keys
locks, keys = read()
part1 = 0
for lock in locks:
    for key in keys:
        if all(k >= l for k, l in zip(key, lock)):
            part1 += 1
print(part1)