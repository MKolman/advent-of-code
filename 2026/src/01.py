from sys import stdin

cnt = [0]*1000
for line in stdin:
    cnt[int(line)] += 1

(a, _), (b, _), (c,_), *_, (x, _), (y, _), (z, _) = sorted(filter(lambda x: x[1] > 0, enumerate(cnt)), key=lambda x: x[1], reverse=True)
print(a*b*c)
print(x*y*z)