*r,=map(str.split,open(0))
m=lambda d,x,y:(x+(d=='R')-(d=='L'),y+(d=='U')-(d=='D'))
f=lambda t,h:i if(i:=(min(t[0]+1,max(t[0]-1,h[0])),min(t[1]+1,max(t[1]-1,h[1]))))!=h else t
def s(n):
 a,v=[(0,0)]*n,{}
 for d,n in r:
  for _ in ' '*int(n):
   a[0]=m(d,*a[0])
   for i in range(1,len(a)):a[i]=f(a[i],a[i-1])
   v[a[-1]]=1
 return len(v)
print(s(2),s(10))