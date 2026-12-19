# -*- coding: utf-8 -*-
"""开发用：对我们自己启动的测试靶窗口做一次真实的鼠标拖选，触发划词卡片的全局钩子。"""
import ctypes
import json
import os
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
RECT_FILE = os.path.join(HERE, "rect.json")

user32 = ctypes.windll.user32

# 等待靶窗口写好坐标
rects = None
for _ in range(80):
    if os.path.exists(RECT_FILE):
        try:
            with open(RECT_FILE, "r", encoding="utf-8-sig") as f:
                rects = json.load(f)
            break
        except Exception:
            pass
    time.sleep(0.1)
if not rects:
    print("rect.json not found")
    sys.exit(1)

box = rects["box"]
print("box rect:", box)

y_offset = int(sys.argv[1]) if len(sys.argv) > 1 else 22
x_ratio = float(sys.argv[2]) if len(sys.argv) > 2 else 0.52
x0 = box[0] + 6
y0 = box[1] + y_offset
x1 = box[0] + int(box[2] * x_ratio)
target_x = int(x1)

user32.SetCursorPos(int(x0), int(y0))
time.sleep(0.3)
user32.mouse_event(0x0002, 0, 0, 0, 0)  # LEFTDOWN
time.sleep(0.12)
# 用相对移动（MOUSEEVENTF_MOVE）驱动真实光标，这样低层钩子能收到 WM_MOUSEMOVE
steps = 28
total_dx = target_x - int(x0)
sent = 0
for i in range(1, steps + 1):
    want = int(total_dx * i / steps)
    dx = want - sent
    sent = want
    user32.mouse_event(0x0001, dx, 0, 0, 0)  # MOUSEEVENTF_MOVE（相对）
    time.sleep(0.012)
time.sleep(0.15)
user32.mouse_event(0x0004, 0, 0, 0, 0)  # LEFTUP
print("dragged from", x0, y0, "toward", target_x, y0, "(relative move, dx total", total_dx, ")")
time.sleep(2.0)
