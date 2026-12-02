import itertools


def solve1(program: str) -> int:
    cmap = itertools.cycle("roygbv")
    # robot start at waypoint "r"
    next(cmap)

    distance = 0
    # fetch next instruction from program
    for ins in program:
        # pop next waypoint until we reach instructed one
        while 1:
            w = next(cmap)
            distance += 1
            if w == ins:
                break

    return distance


def count(txt: str, reverse: bool) -> dict[str, int]:
    # count waypoints in list
    kvs = {wp: 0 for wp in "roygbv"}
    for v in txt:
        kvs[v] = kvs.get(v, 0) + 1

    return kvs


def solve2(program: str) -> int:
    MAP = "roygbv"
    # robot start at waypoint "r"
    pos = "r"

    # program order does not matter as it will be rearranged
    # count each waypoint color and return a (color, count) list
    wps = count(program, False)

    distance = 0

    while 1:
        # find the next available waypoint farthest away from position
        map = itertools.cycle(reversed(MAP))
        while next(map) != pos:
            pass
        # HACK: recycle N-1 so that next call to next() will be equal to pos
        for _ in range(5):
            next(map)

        cont = False
        for i in range(6):
            # next possible waypoint, farthest away from pos
            nwp = next(map)
            # check if waypoint is available in program
            if wps[nwp] > 0:
                # increment distance from previous waypoint to next
                delta = MAP.index(nwp) - MAP.index(pos)
                if delta > 0:
                    distance += delta
                else:
                    distance += delta + 6

                # remove from program
                wps[nwp] -= 1
                # store current waypoint
                pos = nwp
                cont = True
                break

        if not cont:
            break

    return distance


def main() -> None:
    INPUT = open("input").read().strip("\n")

    print("EX11= ", solve1("roygbv"))
    print("EX12= ", solve1("vbgyor"))
    print("EX13= ", solve1("vvvvvv"))
    print("S1 = ", solve1(INPUT))
    print("EX21= ", solve2("vrvbvg"))
    print("EX22= ", solve2("groovyyoyo"))
    print("EX23= ", solve2("roygbvroygbvroygbv"))
    print("S2 = ", solve2(INPUT))
