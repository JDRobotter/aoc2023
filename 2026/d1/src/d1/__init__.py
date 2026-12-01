import operator
from functools import reduce

EX1 = """57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
"""


def load_input(txt: str) -> list[int]:
    return [int(line) for line in txt.split("\n") if line != ""]


def count_input(txt: str, reverse: bool) -> list[tuple[int, int]]:
    ids = load_input(txt)

    # count IDs in list
    kvs = {}
    for v in ids:
        kvs[v] = kvs.get(v, 0) + 1

    # find 3 most common IDs
    return sorted([(v, k) for (k, v) in kvs.items()], reverse=reverse)


def solve1(txt: str) -> int:
    # multiply the 3 most common IDs
    count = count_input(txt, True)
    return reduce(operator.mul, [v for (_, v) in count[0:3]])


def solve2(txt: str) -> int:
    # multiply the 3 least common IDs
    count = count_input(txt, False)
    return reduce(operator.mul, [v for (_, v) in count[0:3]])


def main() -> None:
    IN = open("input", "r").read()
    print("EX1:", solve1(EX1))
    print("S1 :", solve1(IN))
    print("EX2:", solve2(EX1))
    print("S2 :", solve2(IN))
