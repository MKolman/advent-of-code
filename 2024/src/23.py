from collections import defaultdict as dd
from itertools import chain, combinations

def powerset(iterable):
    s = list(iterable)
    return chain.from_iterable(combinations(s, r) for r in range(len(s), -1, -1))

def read():
    conn = dd(set)
    for line in open(0):
        a, b = line.strip().split('-')
        conn[a].add(b)
        conn[b].add(a)
    return conn

def find_triples(conn):
    triples = set()
    for a in conn:
        if not a.startswith('t'):
            continue
        for b in conn[a]:
            for c in conn[a] & conn[b]:
                triples.add(tuple(sorted([a, b, c])))
    return len(triples)

def check_clique(conn, clique):
    return all(b in conn[a] for a in clique for b in clique if a != b)

def find_biggest(conn, node):
    for subset in powerset(conn[node]):
        if check_clique(conn, subset):
            return set(subset) | {node}
 
conn = read()
print(find_triples(conn))
biggest = 0
password = ''
for computer in sorted(conn, key=lambda x: len(conn[x]), reverse=True):
    if len(conn[computer]) <= biggest:
        break
    candidate = find_biggest(conn, computer)
    if len(candidate) > biggest:
        biggest = len(candidate)
        password = ','.join(sorted(candidate))
print(password)
