def read():
    gifts = []
    trees = []
    stdin = open(0)
    for line in stdin:
        if line.endswith(":\n"):
            gift = []
            for line in stdin:
                if line == "\n":
                    break
                gift.append(line.strip())
            gifts.append(gift)
        elif line.strip():
            size, *amounts = line.strip().split()
            trees.append((tuple(map(int, size[:-1].split('x'))), tuple(map(int, amounts))))
    return gifts, trees
gifts, trees = read()
print("Gifts:", *gifts, sep="\n- ")
print("Trees:", *trees, sep="\n- ")