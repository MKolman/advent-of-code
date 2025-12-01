import re
mul = re.compile("mul\(([0-9]{1,3}),([0-9]{1,3})\)|do\(\)|don't\(\)")

part1 = part2 = 0
do = True
for gr in mul.finditer(open(0).read()):
    if gr.group() == "do()":
        do = True
    elif gr.group() == "don't()":
        do = False
    else:
        a, b = map(int, gr.groups())
        part1 += a * b
        part2 += a * b * do
print(part1)
print(part2)