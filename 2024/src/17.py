from dataclasses import dataclass

@dataclass
class Computer:
    regA: int
    regB: int
    regC: int
    ops: list[int]
    prn: list[int]
    ptr: int = 0

    def combo(self, op: int) -> int:
        return [0, 1, 2, 3, self.regA, self.regB, self.regC, None][op]
    
    def adv(self, op: int):
        self.regA >>= self.combo(op)
    
    def bxl(self, op: int):
        self.regB ^= op
    
    def bst(self, op: int):
        self.regB = self.combo(op) % 8
    
    def jnz(self, op: int):
        if self.regA == 0:
            return
        self.ptr = op-2
    
    def bxc(self, op: int):
        self.regB ^= self.regC
    
    def out(self, op: int):
        self.prn.append(self.combo(op)%8)
    
    def bdv(self, op: int):
        self.regB = self.regA >> self.combo(op)
    
    def cdv(self, op: int):
        self.regC = self.regA >> self.combo(op)
    
    def get_f(self, op: int):
        return [self.adv, self.bxl, self.bst, self.jnz, self.bxc, self.out, self.bdv, self.cdv][op]
    
    def run(self):
        while self.ptr < len(self.ops):
            self.get_f(self.ops[self.ptr])(self.ops[self.ptr+1])
            self.ptr += 2
        return self.prn


A = int(input().split(': ')[1])
B = int(input().split(': ')[1])
C = int(input().split(': ')[1])
input()
*ops, = map(int, input().split(': ')[1].split(','))
comp = Computer(A, B, C, ops, [])
print(*comp.run(), sep=",")

"""
Code is:
while A:
    B = A % 8
    B ^= 5
    C = A >> B
    B ^= 6
    A >>= 3
    B ^= C
    print(B % 8)

AKA:
while A:
    B = (A % 8)^5
    print((B^6^(A>>B)) % 8)
    A //= 8
"""

# build A 3 bits at a time
def buildA(A: int, ops: list[int], idx: int) -> int:
    if idx == len(ops):
        return A
    for chunk in range(8):
        tmpA = (A<<3) ^ chunk
        B = (tmpA % 8)^5
        if (B^6^(tmpA>>B)) % 8 == ops[idx]:
            if fullA := buildA(tmpA, ops, idx+1):
                return fullA
    return 0
A = buildA(0, ops[::-1], 0)
print(A)
