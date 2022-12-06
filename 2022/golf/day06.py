c=input()
f=lambda n:[i+n for i in range(len(c))if len(set(c[i:i+n]))==n][0]
print(f(4),f(14))