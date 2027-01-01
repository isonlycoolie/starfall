"""Says whether the board is drawn, and drawn right, in a picture of the screen (bmp): its right side, below its buttons."""
import struct, sys

data = open(sys.argv[1], "rb").read()
start, = struct.unpack_from("<I", data, 10)
wide, high = struct.unpack_from("<ii", data, 18)
size = struct.unpack_from("<H", data, 28)[0] // 8
row = (wide * size + 3) // 4 * 4
tall = abs(high)
def is_dark(x, y):
    at = start + (y if high < 0 else tall - 1 - y) * row + x * size
    return min(data[at : at + 3]) < 140
rows = range(int(tall * 0.10), int(tall * 0.72))
dark = sum(is_dark(x, y) for y in rows for x in range(int(wide * 0.63), int(wide * 0.97)))
# A picture that is put together wrong is dark and light in turns, all the way down. Nothing that is drawn is.
turns = max(sum(is_dark(x, y) != is_dark(x, y + 1) for y in rows) for x in range(int(wide * 0.63), int(wide * 0.97)))
most = len(rows) * len(range(int(wide * 0.63), int(wide * 0.97))) // 4  # so much is never drawn: then it is black
print(f"{dark} drawn points, {turns} turns from light to dark")
sys.exit(dark < 150 or dark > most or turns > 90)
