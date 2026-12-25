"""复用既有 PoliceMenu 品牌像素，生成无插画的 1180×70 BGRA 顶栏。"""
from pathlib import Path
from PIL import Image

root = Path(__file__).resolve().parent.parent / 'src'
source = Image.frombytes('RGBA', (1180, 88), (root / 'f4_header.bgra').read_bytes(), 'raw', 'BGRA')
logo = source.crop((25, 20, 282, 65))
pixels = []
for red, green, blue, _ in logo.getdata():
    # 旧顶栏底色为深蓝。保留明亮品牌字形及描边覆盖率。
    maximum = max(red, green, blue)
    alpha = min(255, max(0, (maximum - 63) * 255 // 132))
    pixels.append((red, green, blue, alpha))
logo.putdata(pixels)
logo = logo.resize((218, 38), Image.Resampling.LANCZOS)
header = Image.new('RGBA', (1180, 70))
header.putdata([(int(20 - 8 * x / 1179), int(38 - 17 * x / 1179),
                 int(44 - 20 * x / 1179), 255) for y in range(70) for x in range(1180)])
header.alpha_composite(logo, (24, 16))
header.paste((43, 56, 62, 255), (1, 69, 1179, 70))
(root / 'f4_header_v31.bgra').write_bytes(header.tobytes('raw', 'BGRA'))
