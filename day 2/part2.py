def calc_dist(instructions):
    rainbow = ["r", "o", "y", "g", "b", "v"]
    pos = 0
    for i in instructions:
        pos += 1
        while rainbow[pos % len(rainbow)] != i:
            pos += 1
    return pos 

with open("input.txt", "r") as file:
    instructions = file.read().strip()
rank = {char: i for i, char in enumerate("rvbgyo")}
sorted_instructions = sorted(instructions, key=lambda x: rank[x])
print(calc_dist(sorted_instructions))


