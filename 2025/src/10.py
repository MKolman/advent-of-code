from itertools import combinations
def solve(lights, buttons):
    if not any(lights):
        return 0
    for i in range(len(buttons)):
        for subset in combinations(buttons, i+1):
            pressed = [False for _ in lights]
            for b in subset:
                for idx in b:
                    pressed[idx] = not pressed[idx]
            if pressed == lights:
                return i+1
    assert False, ("Unsolvable", lights, buttons)

def solve2(lights, buttons, memo = None, limit=float('inf')):
    if not any(lights):
        return 0
    if limit <= 0:
        return float('inf')
    union = set().union(*buttons)
    if any(l > 0 and idx not in union for idx, l in enumerate(lights)):
        return float('inf')
    
    if memo is None: memo = {}
    key = (lights, len(buttons))
    if key in memo:
        return memo[key]
    best = float('inf')
    button = buttons[-1]
    max_rep = min(lights[idx] for idx in button)
    for r in range(max_rep + 1):
        new_lights = tuple(l - (idx in button) * r for idx, l in enumerate(lights))
        res = solve2(new_lights, buttons[:-1], memo, min(best, limit) - r)
        best = min(best, res + r)
    memo[key] = best
    return best

def sort_buttons(buttons):
    button_count = [0] * len(lights)
    for b in buttons:
        for idx in b:
            button_count[idx] += 1
    lights_order = sorted(range(len(lights)), key=button_count.__getitem__)
    sorted_buttons = []
    for light in lights_order:
        add, leave = [], []
        for b in buttons:
            if light in b:
                add.append(b)
            else:
                leave.append(b)
        add.sort(key=len, reverse=True)
        sorted_buttons.extend(add)
        buttons = leave
    # assert len(sorted_buttons) == len(buttons)
    return sorted_buttons[::-1]
part1 = part2 = 0
for case, line in enumerate(open(0)):
    lights, *buttons, joltage = line.split()
    lights = [x == '#' for x in lights[1:-1]]
    buttons = [set(map(int, b[1:-1].split(','))) for b in buttons]
    buttons = sort_buttons(buttons)
    joltage = tuple(map(int, joltage[1:-1].split(',')))
    part1 += solve(lights, buttons)
    res = solve2(joltage, buttons)
    print(case, res)
    part2 += res
print(part1)
print(part2)