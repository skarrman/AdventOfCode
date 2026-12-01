import os


def get_input():
    with open("input.txt") as f:
        input = [int(i) for i in f.readlines()]
        return input


def part_1(input):
    occs = {n: input.count(n) for n in input}
    sorted_occs = [x for x in reversed(
        list(map(lambda occ: occ[0], sorted(occs.items(), key=lambda occ: occ[1]))))]
    return sorted_occs[0]*sorted_occs[1]*sorted_occs[2]


def part_2(input):
    occs = {n: input.count(n) for n in input}
    sorted_occs = [x for x in
                   list(map(lambda occ: occ[0], sorted(occs.items(), key=lambda occ: occ[1])))]
    return sorted_occs[0]*sorted_occs[1]*sorted_occs[2]


def main():
    input = get_input()
    print(part_2(
        input) if 'part' in os.environ and os.environ['part'] == "part2" else part_1(input))


if __name__ == "__main__":
    main()
