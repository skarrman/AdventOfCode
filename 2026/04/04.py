import os
import itertools


def get_input():
    with open("input.txt") as f:
        return f.read().splitlines()


def find_shortest_instruction(original):
    for l in range(1, len(original)+1):
        ins = original[0:l]
        found = False
        for i, c in enumerate(original):
            found = True
            if c != '?':
                if ins[i % l] == '?':
                    ins = ins[:i % l] + c + ins[(i % l) + 1:]
                elif ins[i % l] != c:
                    found = False
                    break
        if found:
            return l


def part_1(input):
    tot = 0
    for original in input:
        tot += find_shortest_instruction(original)
    return tot


def part_2(input):
    original = "".join(input)
    return find_shortest_instruction(original)


def main():
    input = get_input()
    print(part_2(
        input) if 'part' in os.environ and os.environ['part'] == "part2" else part_1(input))


if __name__ == "__main__":
    main()
