def read():
    stdin = open(0)
    start_vals = {}
    while line := stdin.readline().strip():
        key, val = line.split(': ')
        start_vals[key] = int(val)
    eqs = []
    defined = set(start_vals)
    deffered = []
    for line in stdin:
        eq, res = line.strip().split(' -> ')
        a, _, b = eq.split()
        if a not in defined or b not in defined:
            deffered.append((eq, res))
            continue
        defined.add(res)
        eqs.append((res, eq.replace('AND', '&').replace('XOR', '^').replace('OR', '|')))

    while deffered:
        dedeferred = []
        for eq, res in deffered:
            a, _, b = eq.split()
            if a not in defined or b not in defined:
                dedeferred.append((eq, res))
                continue
            defined.add(res)
            eqs.append((res, eq.replace('AND', '&').replace('XOR', '^').replace('OR', '|')))
        deffered = dedeferred
    return start_vals, eqs

def run_gates(vals, eqs):
    for key, val in eqs:
        vals[key] = eval(val, vals)
    return vals

def run_gates_rec(vals, eq_dict, var):
    if var in vals:
        return vals[var]
    a, _, b = eq_dict[var].split()
    vals[a] = run_gates_rec(vals, eq_dict, a)
    vals[b] = run_gates_rec(vals, eq_dict, a)
    vals[var] = eval(eq_dict[var], vals)
    return vals[var]


def get_val(prefix, vals):
    result = 0
    for i in range(100):
        key = f'{prefix}{i:02}'
        if key in vals:
            result += vals[key] << i
        else:
            break
    return result

def add(x, y, eqs):
    vals = dict()
    for i in range(45):
        vals[f"x{i:02}"] = (x >> i) & 1
        vals[f"y{i:02}"] = (y >> i) & 1
    raw_memo = dict()
    z = 0
    for bit in range(46):
        raw = get_raw(eqs, f'z{bit:02}', raw_memo)
        if raw is None:
            return None
        z += eval(raw, vals) << bit
    return z


def get_raw(eqs, var, raw_memo):
    if var not in eqs:
        return var
    if var in raw_memo:
        return raw_memo[var]
    raw_memo[var] = None
    a, op, b = eqs[var].split()
    araw = get_raw(eqs, a, raw_memo)
    braw = get_raw(eqs, b, raw_memo)
    if araw is None or braw is None:
        return None
    raw_memo[var] = f'({araw} {op} {braw})'
    return raw_memo[var]

def run_one(x, y, eq_dict, var):
    vals = dict()
    for i in range(45):
        vals[f"x{i:02}"] = (x >> i) & 1
        vals[f"y{i:02}"] = (y >> i) & 1
    raw = get_raw(eq_dict, var, dict())
    if raw is None:
        return None
    return eval(raw, vals)

vals, eqs = read()
new_vals = run_gates(dict(vals), eqs)



print(get_val('z', new_vals))
def get_broken_bits(eqs):
    broken_bits = set()
    for i in range(45):
        x = 1 << i
        z = add(x, 0, eqs)
        broken_bits |= {i for i in range(46) if z & (1 << i)}^{i for i in range(46) if x & (1 << i)}
        z = add(0, x, eqs)
        broken_bits |= {i for i in range(46) if z & (1 << i)}^{i for i in range(46) if x & (1 << i)}
        z = add(x, x, eqs)
        broken_bits |= {i for i in range(46) if z & (1 << i)}^{i for i in range(46) if (x+x) & (1 << i)}
    return broken_bits

def verify_bit(eqs, bit):
    zvar = f'z{bit:02}'
    for i in range(max(0, bit-2), min(45, bit+3)):
        x = 1 << i
        z = run_one(x, 0, eqs, zvar)
        if z is None or bool(z) != (i == bit):
            # print(f"{x}+0={z} which fails test for {zvar} on bit {i}")
            return False
        z = run_one(0, x, eqs, zvar)
        if z is None or bool(z) != (i == bit):
            # print(f"0+{x}={z} which fails test for {zvar} on bit {i}")
            return False
        z = run_one(x, x, eqs, zvar)
        if z is None or bool(z) != (i == bit-1):
            # print(f"{x}+{x}={z} which fails test for {zvar} on bit {i}")
            return False
    return True


def get_deps(eqs, var):
    if var not in eqs:
        return []
    a, _, b = eqs[var].split()
    return [var] + get_deps(eqs, a) + get_deps(eqs, b)

def fix_bit(eqs, bit):
    eq_dict = dict(eqs)
    eq_num = {k:idx for idx, (k, v) in enumerate(eqs)}
    deps = get_deps(eq_dict, f'z{bit:02}')
    print('.'* len(deps), end='\r')
    for dep in deps:
        print('x', end='', flush=True)
        for o in eq_dict:
            eq_dict[o], eq_dict[dep] = eq_dict[dep], eq_dict[o]
            eqs[eq_num[dep]] = (dep, eq_dict[dep])
            eqs[eq_num[o]] = (o, eq_dict[o])
            if verify_bit(eq_dict, bit) and bit not in get_broken_bits(eq_dict):
                print('\nFixed', dep, '->', o)
                return dep, o
            eq_dict[o], eq_dict[dep] = eq_dict[dep], eq_dict[o]
            eqs[eq_num[dep]] = (dep, eq_dict[dep])
            eqs[eq_num[o]] = (o, eq_dict[o])
    print("\nFailed to fix bit", bit)

all_fixes = ['z07', 'shj', 'tpk', 'wkb']
all_fixes = []
for bit in list(get_broken_bits(dict(eqs))):
    print("Trying bit", bit)
    all_fixes.append(fix_bit(eqs, bit) or ('?', '?'))
part2 = []
for a, b in all_fixes:
    if a != b:
        part2 += [a, b]
print(*sorted(part2), sep=',')
