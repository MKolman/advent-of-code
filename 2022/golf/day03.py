*f,=open(0)
i=iter(f)
s=lambda x,y,z:a-96if(a:=ord(*(set(x)&set(y)&set(z))))>96else a-38
print(sum(s(l,l[:(n:=len(l)//2)],l[n:])for l in f),sum(s(l[:-1],next(i),next(i))for l in i))