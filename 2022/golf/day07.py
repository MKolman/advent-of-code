*l,=f={}
for a,b,*c in map(str.split,open(0)):
 if'$cd'==a+b:l=(c[0],*l)[(c[0]<'/')*2:]
 d=l
 while d:f[d]=int(a*a.isdigit()or 0)+f.get(d,0);d=d[1:]
print(sum(f[v]*(f[v]<=1e5)for v in f),min(f[v]for v in f if f[v]>=f['/',]-4e7))