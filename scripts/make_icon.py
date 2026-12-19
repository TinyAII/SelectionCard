# -*- coding: utf-8 -*-
"""生成应用图标：蓝色圆角方块 + 白色“被选中的文字”线条 + 光标。"""
from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parent.parent
ICON_DIR = ROOT / "src-tauri" / "icons"
ICON_DIR.mkdir(parents=True, exist_ok=True)

S = 1024

# 背景渐变
top = (59, 130, 246)
bottom = (29, 78, 216)
grad = Image.new("RGBA", (S, S))
gd = ImageDraw.Draw(grad)
for y in range(S):
    t = y / (S - 1)
    c = tuple(int(top[i] + (bottom[i] - top[i]) * t) for i in range(3)) + (255,)
    gd.line([(0, y), (S, y)], fill=c)

mask = Image.new("L", (S, S), 0)
ImageDraw.Draw(mask).rounded_rectangle([40, 40, S - 40, S - 40], radius=230, fill=255)
img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
img.paste(grad, (0, 0), mask)

d = ImageDraw.Draw(img)
white = (255, 255, 255, 255)

# 三行“文字”
d.rounded_rectangle([230, 300, 640, 382], radius=41, fill=white)
d.rounded_rectangle([230, 466, 560, 548], radius=41, fill=white)
d.rounded_rectangle([230, 632, 690, 714], radius=41, fill=white)

# 浅蓝色文字光标
d.rounded_rectangle([742, 268, 798, 760], radius=28, fill=(191, 219, 254, 255))

# 保存各种尺寸
img.resize((512, 512), Image.LANCZOS).save(ICON_DIR / "icon.png")
img.resize((32, 32), Image.LANCZOS).save(ICON_DIR / "32x32.png")
img.resize((128, 128), Image.LANCZOS).save(ICON_DIR / "128x128.png")
img.resize((256, 256), Image.LANCZOS).save(ICON_DIR / "128x128@2x.png")
img.save(ICON_DIR / "icon.ico", format="ICO", sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])
print("icons written to", ICON_DIR)
