"""
Generate a valid Windows ICO file (32x32, 32-bit BMP) for Tauri.
"""
import struct
import os

def create_ico(filepath, size=32):
    """Create a valid Windows ICO with BMP format (not PNG-in-ICO)."""
    # BMP info header for 32x32, 32-bit BGRA
    bmp_header_size = 40
    pixel_data_size = size * size * 4  # 32-bit BGRA
    # BMP rows are stored bottom-up, each row padded to 4 bytes
    row_size = ((size * 4 + 3) & ~3)
    image_data_size = row_size * size

    # BITMAPINFOHEADER
    bmp_header = struct.pack('<IiiHHIIiiII',
        bmp_header_size,      # biSize
        size,                 # biWidth
        size * 2,             # biHeight (doubled for ICO format: XOR + AND masks)
        1,                    # biPlanes
        32,                   # biBitCount
        0,                    # biCompression (BI_RGB)
        image_data_size * 2,  # biSizeImage (XOR + AND)
        0,                    # biXPelsPerMeter
        0,                    # biYPelsPerMeter
        0,                    # biClrUsed
        0                     # biClrImportant
    )

    # Create a purple gradient icon (RGBA)
    xor_data = bytearray()
    and_data = bytearray()

    for y in range(size):
        # AND mask row (1 bit per pixel, all zeros = fully opaque)
        and_row = bytearray(row_size)
        and_data.extend(and_row)

        # XOR data row (BGRA, bottom-up)
        for x in range(size):
            # Purple gradient
            r = 79
            g = 70
            b = 229
            a = 255
            xor_data.extend([b, g, r, a])  # BGRA order

    # ICO file structure
    num_images = 1
    ico_header = struct.pack('<HHH', 0, 1, num_images)

    # ICO directory entry
    data_offset = 6 + 16 * num_images  # header + entries
    ico_entry = struct.pack('<BBBBHHII',
        size if size < 256 else 0,  # width
        size if size < 256 else 0,  # height
        0,          # color count
        0,          # reserved
        1,          # color planes
        32,         # bits per pixel
        len(xor_data) + len(and_data),  # image data size
        data_offset  # offset to image data
    )

    with open(filepath, 'wb') as f:
        f.write(ico_header)
        f.write(ico_entry)
        f.write(xor_data)
        f.write(and_data)

    print(f"Created {filepath} ({os.path.getsize(filepath)} bytes)")

if __name__ == '__main__':
    icons_dir = os.path.dirname(os.path.abspath(__file__))
    create_ico(os.path.join(icons_dir, 'icon.ico'), 32)
