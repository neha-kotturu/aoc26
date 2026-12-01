from collections import Counter
from math import prod

with open('input.txt') as f:
    freq = Counter(map(int, f))

top3 = sorted(freq, key=freq.get)[-3:]

print(prod(top3))