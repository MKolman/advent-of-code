from collections import defaultdict as dd

def blink(cnt):
    result = dd(int)
    for n, c in cnt.items():
        sn = str(n)
        if n == 0:
            result[1] += c
        elif len(sn) % 2 == 0:
            result[int(sn[:len(sn)//2])] += c
            result[int(sn[len(sn)//2:])] += c
        else:
            result[n * 2024] += c
    return result


def main():
    cnt = {int(n):1 for n in input().split()}
    for _ in range(25):
        cnt = blink(cnt)
    print(sum(cnt.values()))
    for _ in range(50):
        cnt = blink(cnt)
    print(sum(cnt.values()))

if __name__ == "__main__":
    main()