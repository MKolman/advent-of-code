f={}
for a,b,*c in map(str.split,open(0)):
 if['$','cd']==[a,b]:l=('/',)if c[0]=='/'else l[1:]if c[0]=='..'else(c[0],*l)
 if a.isdigit():
  for i in range(len(l)):f[l[i:]]=int(a)+f.get(l[i:],0)
print(sum(f[v]*(f[v]<=1e5)for v in f),min(f[v]for v in f if f[v]>=f['/',]-4e7))