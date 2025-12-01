MOD = 16777216
def evolve(s, n):
    for _ in range(n):
        s ^= (s << 6) % MOD
        s ^= (s >> 5) % MOD
        s ^= (s << 11) % MOD
    return s
def make_buys(s):
    seq = dict()
    hist = [s]
    for i in range(2000):
        prev = s
        s ^= (s << 6) % MOD
        s ^= (s >> 5) % MOD
        s ^= (s << 11) % MOD
        hist.append((s%10) - (prev%10))
        if i >= 4:
            key = tuple(hist[-4:])
            if key not in seq:
                seq[key] = s % 10
    return seq

def join(a, b):
    for k, v in b.items():
        a[k] = a.get(k, 0) + v
    return a

secrets = list(map(int, open(0)))

part1 = 0
for s in secrets:
    part1 += evolve(s, 2000)
print(part1)

total = dict()
for i, s in enumerate(secrets):
    total = join(total, make_buys(s))
print(max(total.values()))
