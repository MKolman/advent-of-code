def is_safe(nums):
    return not(nums != sorted(nums) != nums[::-1]) and all(abs(x-y) in (1, 2, 3) for x, y in zip(nums, nums[1:]))
cnt1 = cnt2 = 0
for line in open(0):
    *nums, = map(int, line.split())
    cnt1 += is_safe(nums)
    cnt2 += any(is_safe(nums[:i] + nums[i+1:]) for i in range(len(nums)))
print(cnt1)
print(cnt2)
