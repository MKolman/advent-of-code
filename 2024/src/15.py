from sys import stdin

def get_map():
    boulders = set()
    walls = set()
    robot = None
    row = 0
    for line in stdin:
        if not line.strip():
            break
        for col, c in enumerate(line):
            if c == '#':
                walls.add((row + col * 1j))
            elif c == 'O':
                boulders.add((row + col * 1j))
            elif c == '@':
                robot = row + col * 1j
            else:
                assert c == '.' or c == '\n', repr(c)
        row += 1
    return walls, boulders, robot

def get_moves():
    rpl = {a: b for a, b in zip('^>v<', [-1, 1j, 1, -1j])}
    return list(map(rpl.get, ''.join(map(str.strip, stdin))))

def gps(x):
    return x.real * 100 + x.imag

def make_move(boulders, walls, robot, move):
    new_robot = robot + move
    bold_check = new_robot
    while bold_check in boulders:
        bold_check += move
    if bold_check in walls:
        return robot

    if new_robot in boulders:
        boulders.remove(new_robot)
        boulders.add(bold_check)
    return new_robot

def move_boulders(boulders, walls, start, move):
    moved = set()
    if move.real == 0:
        while start in boulders or start - 1j in boulders:
            if start in boulders:
                moved.add(start)
            if start - 1j in boulders:
                moved.add(start - 1j)
            start += move
        if start in walls:
            return set()
        return moved
    q = [start]
    moved = {start}
    while q:
        x = q.pop()
        y = x + move
        if y in walls or y + 1j in walls:
            return set()
        for dy in [-1j, 0, 1j]:
            if y + dy in boulders and y + dy not in moved:
                moved.add(y + dy)
                q.append(y + dy)
    return moved


def make_move2(boulders, walls, robot, move):
    new_robot = robot + move
    if new_robot in walls:
        return robot
    if new_robot in boulders:
        moved = move_boulders(boulders, walls, new_robot, move)
        if not moved:
            return robot
        boulders -= moved
        boulders |= {x + move for x in moved}
        return new_robot
    if new_robot - 1j in boulders:
        moved = move_boulders(boulders, walls, new_robot-1j, move)
        if not moved:
            return robot
        boulders -= moved
        boulders |= {x + move for x in moved}
        return new_robot
    return new_robot

def prn(boulders, walls, robot):
    H = int(max(x.real for x in walls)) + 1
    W = int(max(x.imag for x in walls)) + 1
    for i in range(H):
        for j in range(W):
            if i + j * 1j in walls:
                print('#', end='')
            elif i + j * 1j in boulders:
                print('O', end='')
            elif i + j * 1j == robot:
                print('@', end='')
            else:
                print('.', end='')
        print()
def prn(boulders, walls, robot, moved):
    H = int(max(x.real for x in walls)) + 1
    W = int(max(x.imag for x in walls)) + 1
    for i in range(H):
        j = 0
        while j < W:
            if moved == i + j * 1j:
                print('X', end='')
            elif i + j * 1j == robot:
                print('@', end='')
            elif i + j * 1j in walls:
                print('#', end='')
            elif i + j * 1j in boulders:
                print('[', end='')
            elif i + j * 1j-1j in boulders:
                print(']', end='')
            else:
                print('.', end='')
            j += 1
        print()


walls, boulders, robot = get_map()
boulders2, robot2 = {b.real + b.imag * 2j for b in boulders}, robot.real + robot.imag * 2j # save for part2
moves = get_moves()
for move in moves:
    robot = make_move(boulders, walls, robot, move)
print(int(sum(map(gps, boulders))))

walls = {w.real + w.imag * 2j for w in walls} | {w.real + w.imag*2j + 1j for w in walls}
for move in moves:
    robot2 = make_move2(boulders2, walls, robot2, move)
print(int(sum(map(gps, boulders2))))