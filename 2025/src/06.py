
def parse2(nums: list[str]) -> list[int]:
    max_len = max(map(len, nums))
    result = []
    for i in range(max_len):
        cur = 0
        for x in nums:
            if x[i] == ' ':
                continue
            cur = cur * 10 + int(x[i])
        result.append(cur)
    return result

def split_nums(lines: list[str]):
    prev = 0
    nums = []
    for i in range(len(lines[0])):
        if all(l[i] in ' \n' for l in lines):
            nums.append([l[prev:i] for l in lines])
            prev = i+1
    return [list(map(int, n)) for n in nums], [parse2(n) for n in nums]

*nums_str, ops_str = open(0)
ops = ops_str.strip().split()
nums1, nums2 = split_nums(nums_str)
for nums in (nums1, nums2):
    solution = 0
    for num, op in zip(nums, ops):
        if op == '+':
            solution += sum(num)
        elif op == '*':
            cur = 1
            for x in num:
                cur *= x
            solution += cur
    print(solution)