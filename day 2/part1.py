def calc_dist(instructions):
    rainbow = ["r", "o", "y", "g", "b", "v"]
    pos = 0
    for i in instructions:
        pos += 1
        while rainbow[pos % len(rainbow)] != i:
            pos += 1
    return pos 

instructions = []
with open("input.txt", "r") as file:
    instructions = list(file.read().strip())
print(calc_dist(instructions))


