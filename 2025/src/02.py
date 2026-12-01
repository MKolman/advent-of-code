def repeats(n):
    for i in range(2, len(n)+1):
        if len(n) % i == 0 and n == n[:(len(n)//i)] * i:
            return True
    return False
part2 = part1 = 0
for s in input().split(','):
    a, b = s.split('-')
    for x in range(int(a), int(b)+1):
        n = str(x)
        if n[:len(n)//2] == n[len(n)//2:]:
            part1 += x
        if repeats(n):
            part2 += x
print(part1)
print(part2)