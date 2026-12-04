import os


def get_input():
    with open("input.txt") as f:
        return f.readlines()


def part_1(input):
    squares = 0
    for y, row in enumerate(input):
        for x, thing in enumerate(row):
            if thing != '#':
                continue
            for _x in range(x+1, len(input[y])):
                if input[y][_x] == '#' and len(input) > y+(_x-x) and input[y+(_x-x)][x] == '#' and input[y+(_x-x)][_x] == '#':
                    squares += 1
    return squares


def part_2(input):
    squares = 0
    for y, row in enumerate(input):
        for x, thing in enumerate(row):
            if thing != '#':
                continue
            for _x in range(x+1, len(input[y])):
                for _y in range(y, len(input)):
                    dx = _x-x
                    dy = _y-y
                    if len(input) <= y+dx or y+dx < 0 or len(input) <= y+dx+dy or y+dx+dy < 0 or len(input[0]) <= x-dy or x-dy < 0 or len(input[0]) <= x + dx - dy or x + dx - dy < 0:
                        continue
                    if input[_y][_x] == '#' and input[y+dx][x-dy] == '#' and input[y+dx+dy][x+dx-dy] == '#':
                        squares += 1
    return squares


def main():
    input = get_input()
    print(part_2(
        input) if 'part' in os.environ and os.environ['part'] == "part2" else part_1(input))


if __name__ == "__main__":
    main()
