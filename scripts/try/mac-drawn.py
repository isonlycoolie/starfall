"""Says whether anything is drawn on the board in a picture of the screen (bmp): the right side of it, below its buttons."""
import struct, sys

data = open(sys.argv[1], "rb").read()
start, = struct.unpack_from("<I", data, 10)
wide, high = struct.unpack_from("<ii", data, 18)
size = struct.unpack_from("<H", data, 28)[0] // 8
row = (wide * size + 3) // 4 * 4
dark = 0
for y in range(int(abs(high) * 0.10), int(abs(high) * 0.72)):
    line = start + (y if high < 0 else high - 1 - y) * row
    for x in range(int(wide * 0.63), int(wide * 0.97)):
        dark += min(data[line + x * size : line + x * size + 3]) < 140
print(f"{dark} drawn points")
sys.exit(dark < 150)
