import os
import itertools


def get_input():
    with open("input.txt") as f:
        return f.read().split(" ")


def calculate_button_press(num, press):
    if "*" in press:
        rhs = (int)(press.replace(
            "[", "").replace("]", "").replace("*", ""))
        return num * rhs
    elif "/" in press:
        rhs = (int)(press.replace(
            "[", "").replace("]", "").replace("/", ""))
        return (int)(num/rhs)
    elif "->" in press:
        rep = press.replace("[", "").replace("]", "").split("->")
        return (int)(str(num).replace(rep[0], rep[1]))
    elif "oct" in press:
        return (int)(str(oct(num).replace("0o", "")))
    elif "bksp" in press:
        return (int)(str(num)[:-1]) if num > 9 else 0
    else:
        add = press.replace("[", "").replace("]", "")
        return (int)(str(num) + add) if num != 0 else (int)(add)


def part_1(input):
    nums = set([0])
    for n in range(1, 4):
        for presses in itertools.product(input, repeat=n):
            num = 0
            for press in presses:
                num = calculate_button_press(num, press)
            nums.add(num)

    return sum(nums)


def part_2(input):
    nums = set()
    new = set([0])
    n = 0
    while len(new) > 0:
        n += 1
        next_new = set()
        for new_num in new:
            for press in input:
                num = new_num
                next = calculate_button_press(num, press)
                if next <= 9999:
                    num = next
                if num not in nums:
                    next_new.add(num)
                    nums.add(num)
        new = next_new

    return sum(nums)


def main():
    input = get_input()
    print(part_2(
        input) if 'part' in os.environ and os.environ['part'] == "part2" else part_1(input))


if __name__ == "__main__":
    main()
