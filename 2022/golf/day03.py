import string
*f,=open(0)
i=iter(f)
s=lambda x,y,z:string.ascii_letters.index(*(set(x)&set(y)&set(z)))+1
print(sum(s(l,l[:(n:=len(l)//2)],l[n:])for l in f),sum(s(l[:-1],next(i),next(i))for l in i))