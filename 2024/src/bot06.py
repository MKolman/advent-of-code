def parse_map(map_str):
    map_lines = map_str.strip().split('\n')
    guard_pos = None
    guard_dir = None
    for y, line in enumerate(map_lines):
        for x, char in enumerate(line):
            if char in '^v<>':
                guard_pos = (x, y)
                guard_dir = char
                break
        if guard_pos:
            break
    return map_lines, guard_pos, guard_dir

def move_guard(map_lines, guard_pos, guard_dir):
    x, y = guard_pos
    if guard_dir == '^':
        new_pos = (x, y - 1)
    elif guard_dir == 'v':
        new_pos = (x, y + 1)
    elif guard_dir == '<':
        new_pos = (x - 1, y)
    elif guard_dir == '>':
        new_pos = (x + 1, y)
    else:
        raise ValueError("Invalid guard direction")
    
    if 0 <= new_pos[1] < len(map_lines) and 0 <= new_pos[0] < len(map_lines[0]) and map_lines[new_pos[1]][new_pos[0]] != '#':
        return new_pos, guard_dir
    else:
        return guard_pos, guard_dir

def simulate_guard(map_str, steps):
    map_lines, guard_pos, guard_dir = parse_map(map_str)
    for _ in range(steps):
        guard_pos, guard_dir = move_guard(map_lines, guard_pos, guard_dir)
    return guard_pos

# Example usage
map_str = """
....#.....
.........#
..........
..#.......
.......#..
..........
.#..^.....
........#.
#.........
......#...
"""
steps = 10
final_guard_pos = simulate_guard(map_str, steps)
print("Final guard position:", final_guard_pos)