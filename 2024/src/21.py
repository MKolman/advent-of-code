def read_codes():
    return list(open(0).read().split())

def step1_map(code):
    match code:
        case 'A':
            return 2 + 3j
        case '0':
            return 1 + 3j
        case '1'|'2'|'3':
            return int(code)-1 + 2j
        case '4'|'5'|'6':
            return int(code)-4 + 1j
        case '7'|'8'|'9':
            return int(code)-7
        case _:
            print('Invalid code', code)
            return None

def step1(code):
    pos = step1_map('A')
    steps = []
    for c in code:
        new_pos = step1_map(c)
        dist = new_pos - pos
        if dist.imag < 0:
            steps += [-1j] * int(abs(dist.imag))
        if dist.real > 0:
            steps += [1] * int(dist.real)
        if dist.imag > 0:
            steps += [1j] * int(dist.imag)
        if dist.real < 0:
            steps += [-1] * int(abs(dist.real))
        steps.append(0)
        pos = new_pos
    return steps

def step2_map(code):
    match code:
        case 0:
            return 2
        case 1:
            return 2 + 1j
        case -1:
            return 1j
        case 1j:
            return 1 + 1j
        case -1j:
            return 1
        case _:
            print('Invalid step2 code', code)
            return None

def step2(code):
    pos = step2_map(0)
    steps = []
    for c in code:
        new_pos = step2_map(c)
        dist = new_pos - pos
        if dist.imag < 0 and pos.real != 0:
            steps += [-1j] * int(abs(dist.imag))
        if dist.real > 0:
            steps += [1] * int(dist.real)
        if dist.imag > 0:
            steps += [1j] * int(dist.imag)
        if dist.real < 0:
            steps += [-1] * int(abs(dist.real))
        if dist.imag < 0 and pos.real == 0:
            steps += [-1j] * int(abs(dist.imag))
        steps.append(0)
        pos = new_pos
    return steps

def to_str(steps):
    result = []
    for s in steps:
        match s:
            case 0:
                result.append('A')
            case 1:
                result.append('>')
            case -1:
                result.append('<')
            case 1j:
                result.append('v')
            case -1j:
                result.append('^')
    return ''.join(result)
def prn(*steps):
    step_chunks = to_str(steps[0]).replace('A', 'A|').split('|')
    step_chunks = [s+' '*(bool(s)) for s in step_chunks]
    print(''.join(step_chunks))
    for s in steps[1:]:
        assert len(s)+1 == len(step_chunks), (len(s), len(step_chunks))
        next_chunks = ['']
        for x, c in zip(s, step_chunks):
            tmp = to_str([x])+' '*(len(c)-1)
            next_chunks[-1] += tmp
            if x == 0:
                next_chunks.append('')
            print(tmp, end='')
        print()
        step_chunks = next_chunks

part1 = 0
for code in read_codes():
    steps1 = step1(code)
    # prn(steps1)
    steps2 = step2(steps1)
    # prn(steps2)
    steps3 = step2(steps2)
    print('<v<A>>^AvA^A<vA<AA>>^AAvA<^A>AAvA^A<vA>^AA<A>A<v<A>A>^AAAvA<^A>A'.replace('A', 'A '))
    prn(steps3, steps2, steps1)
    print(len(steps3), int(code[:3]), len(steps3) * int(code[:3]))
    part1 += len(steps3) * int(code[:3])
    break
print(part1)