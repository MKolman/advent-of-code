
seq = "roygbv"
def solve(prog):
    i = 0
    for c in prog:
        j = i % len(seq)
        k = seq.index(c)
        i += k-j if k > j else len(seq)-j+k
    return i

prog = list(input())
print(solve(prog))
prog.sort(key=lambda x: "rvbgyo".index(x))
print(solve(prog))