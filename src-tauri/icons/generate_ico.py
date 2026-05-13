"""
Generate a valid Windows ICO file that RC.EXE can handle.
Uses standard 1-bit AND mask format.
"""
import struct
import os

def create_valid_ico(filepath, size=32):
    """Create a standard ICO with 32bpp BMP + 1bpp AND mask."""
    # Each row in BMP must be padded to 4 bytes
    xor_row_size = ((size * 4 + 3) & ~3)  # 32bpp BGRA
    and_row_size = ((size // 8 + 3) & ~3)  # 1bpp monochrome

    xor_data_size = xor_row_size * size
    and_data_size = and_row_size * size
    bmp_total_size = 40 + xor_data_size + and_data_size  # header + XOR + AND

    # BITMAPINFOHEADER
    bmp_header = struct.pack('<IIIHHIIiiII',
        40,              # biSize
        size,            # biWidth
        size * 2,        # biHeight (doubled for ICO: XOR AND AND)
        1,               # biPlanes
        32,              # biBitCount
        0,               # biCompression (BI_RGB)
        xor_data_size + and_data_size,  # biSizeImage
        0,               # biXPelsPerMeter
        0,               # biYPelsPerMeter
        0,               # biClrUsed
        0,               # biClrImportant
    )

    # XOR pixel data (BGRA, bottom-up)
    xor_data = bytearray()
    for y in range(size):
        row = bytearray()
        for x in range(size):
            row.extend([229, 70, 79, 255])  # BGRA purple
        # Pad to 4-byte boundary
        padding = xor_row_size - len(row)
        row.extend(b'\x00' * padding)
        xor_data.extend(row)

    # AND mask (1bpp, all zeros = fully opaque, bottom-up)
    and_data = bytearray()
    for y in range(size):
        row = bytearray(and_row_size)  # all zeros
        and_data.extend(row)

    # ICO header
    ico_header = struct.pack('<HHH', 0, 1, 1)  # reserved, type=ICO, count=1

    # ICO directory entry
    data_offset = 6 + 16  # header + 1 entry
    ico_entry = struct.pack('<BBBBHHII',
        0,           # width (0 = 256, but we use 32 which is < 256)
        0,           # height
        0,           # color palette count
        0,           # reserved
        1,           # color planes
        32,          # bits per pixel
        bmp_total_size,  # image data size
        data_offset  # offset
    )
    # Fix: use actual size values
    ico_entry = struct.pack('<BBBBHHII',
        size,        # width
        size,        # height
        0,           # color palette count
        0,           # reserved
        1,           # color planes
        32,          # bits per pixel
        bmp_total_size,  # image data size
        data_offset  # offset
    )

    with open(filepath, 'wb') as f:
        f.write(ico_header)
        f.write(ico_entry)
        f.write(bmp_header)
        f.write(xor_data)
        f.write(and_data)

    actual_size = os.path.getsize(filepath)
    print(f"Created {filepath} ({actual_size} bytes)")
    return actual_size

if __name__ == '__main__':
    d = os.path.dirname(os.path.abspath(__file__))
    create_valid_ico(os.path.join(d, 'icon.ico'), 32)
