"""Uniform PCM quantization on integer ticks (one tick may represent a rational unit)."""


def quantize(x, lo, step, levels):
    """Return code, reconstruction, granular error and overload error.

    Errors are signed input minus output. Clipping first makes overload
    and granular terms disjoint except for the shared zero boundary.
    """
    if not (-1000 <= x <= 1000 and -1000 <= lo <= 1000
            and 1 <= step <= 64 and 2 <= levels <= 64):
        raise ValueError("input/configuration outside lab domain")
    clip = min(max(x, lo), lo + step * (levels - 1))
    code, rem = divmod(clip - lo, step)
    if 2 * rem > step:
        code += 1
    y = lo + step * code
    return code, y, clip - y, x - clip


def oracle(x, lo, step, levels):
    book = [lo + step * i for i in range(levels)]
    code, y = min(enumerate(book), key=lambda pair: (abs(x - pair[1]), pair[0]))
    overload = x - y if x < book[0] or x > book[-1] else 0
    return code, y, x - y - overload, overload


def main():
    count = 0
    for lo in range(-8, 9):
        for step in range(1, 9):
            for levels in range(2, 10):
                hi = lo + step * (levels - 1)
                for x in range(lo - 5, hi + 6):
                    got = quantize(x, lo, step, levels)
                    assert got == oracle(x, lo, step, levels)
                    _, y, granular, overload = got
                    assert granular + overload == x - y
                    assert granular == 0 or overload == 0
                    count += 1
    for invalid in [(0, 0, 0, 2), (0, 0, 1, 1), (1001, 0, 1, 2)]:
        try:
            quantize(*invalid)
        except ValueError:
            pass
        else:
            raise AssertionError("invalid setting accepted")
    print(f"cases={count}")
    for x in (1, 4, 5):
        c, y, g, o = quantize(x, 0, 2, 3)
        print(f"x={x} code={c} reconstruction={y} granular={g} overload={o}")


if __name__ == "__main__":
    main()
