def solve(tv: int, nums: list[int], part2):
    if len(nums) == 1:
        return nums[0] == tv
    v = nums.pop()
    solvable = False
    if v < tv:
        solvable = solve(tv - v, nums, part2)
    if not solvable and tv % v == 0:
        solvable = solve(tv // v, nums, part2)
    sv = str(v)
    if part2 and not solvable and str(tv).endswith(sv):
        solvable = solve(tv // 10**len(sv), nums, part2)
    nums.append(v)
    return solvable


part1 = part2 = 0
for line in open(0):
    tv, nums = line.split(':')
    *nums, = map(int, nums.split())
    tv = int(tv)
    part1 += solve(tv, nums, part2=False) * tv
    part2 += solve(tv, nums, part2=True) * tv
print(part1)
print(part2)