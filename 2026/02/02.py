import os


def get_input():
    with open("input.txt") as f:
        return f.read()


def part_1(input):
    waypoints = ['r', 'o', 'y', 'g', 'b', 'v']
    pos = 0
    dist = 0
    for next in input:
        # print(next, pos, dist)
        while True:
            pos = (pos + 1) % len(waypoints)
            dist += 1
            if next == waypoints[pos]:
                break
    return dist


def part_2(input):
    orders = {'r': ['r', 'v', 'b', 'g', 'y', 'o'],
              'o': ['o', 'r', 'v', 'b', 'g', 'y',],
              'y': ['y', 'o', 'r', 'v', 'b', 'g'],
              'g': ['g', 'y', 'o', 'r', 'v', 'b'],
              'b': ['b', 'g', 'y', 'o', 'r', 'v'],
              'v': ['v', 'b', 'g', 'y', 'o', 'r']}
    curr = 'r'
    dist = 6
    while len(input) > 0:
        dist += 6 * (input.count(curr)-1)
        input = list(filter(lambda x: x != curr, input))
        to_next = 6
        for x in orders[curr]:
            if x in input:
                dist += to_next
                curr = x
                break
            to_next -= 1

    return dist


def main():
    input = get_input()
    print(part_2(
        input) if 'part' in os.environ and os.environ['part'] == "part2" else part_1(input))


if __name__ == "__main__":
    main()
