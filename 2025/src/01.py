v = 50
cnt1 = cnt2 = 0
for line in open(0):
    if not line.strip():
        continue
    prev_zero = v == 0
    v += ((line[0]=='R')*2-1) * int(line[1:])
    if v >= 100:
        cnt2 += v//100
    elif v <= 0:
        cnt2 += (abs(v)-1)//100 + 1 + (v % 100 == 0) - prev_zero
    v %= 100
    cnt1 += v == 0
print(cnt1)
print(cnt2)
