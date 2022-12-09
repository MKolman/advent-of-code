r=''.join(l[0]*int(l[2:])for l in open(0))
def s(l):
 a,v=[0]*l,{}
 for d in r:
  for i in range(l):a[i]+=(2<=abs(z:=a[i-1]-a[i]))*(min(1,max(-1,z.real))+1j*min(1,max(-1,z.imag)))if i else[1,-1,1j,-1j]['RLUD'.index(d)]
  v[a[-1]]=1
 print(len(v))
s(2)
s(10)