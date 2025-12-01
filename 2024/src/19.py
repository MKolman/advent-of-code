def dynamic(towels, pattern, idx, memo):
    if idx == len(pattern):
        return 1
    if memo[idx] is not None:
        return memo[idx]
    memo[idx] = 0
    for t in towels:
        if pattern[idx:idx+len(t)] == t:
            memo[idx] += dynamic(towels, pattern, idx+len(t), memo)
    return memo[idx]
towels, _, *patterns = open(0).read().strip().splitlines()
*towels, = towels.split(', ')
solved = [dynamic(towels, p, 0, [None]*len(p)) for p in patterns]
print(sum(s > 0 for s in solved))
print(sum(solved))

