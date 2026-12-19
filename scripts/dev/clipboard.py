# -*- coding: utf-8 -*-
"""开发用：读取剪贴板文本，验证取词后原剪贴板是否被恢复。"""
import ctypes
import sys

user32 = ctypes.windll.user32
kernel32 = ctypes.windll.kernel32
kernel32.GlobalLock.restype = ctypes.c_void_p
kernel32.GlobalLock.argtypes = [ctypes.c_void_p]
kernel32.GlobalUnlock.argtypes = [ctypes.c_void_p]
user32.GetClipboardData.restype = ctypes.c_void_p
user32.GetClipboardData.argtypes = [ctypes.c_uint]

if "--set" in sys.argv:
    text = sys.argv[sys.argv.index("--set") + 1]
    data = (text + "\0").encode("utf-16-le")
    kernel32.GlobalAlloc.restype = ctypes.c_void_p
    kernel32.GlobalAlloc.argtypes = [ctypes.c_uint, ctypes.c_size_t]
    h = kernel32.GlobalAlloc(0x0002, len(data))
    p = kernel32.GlobalLock(h)
    ctypes.memmove(p, data, len(data))
    kernel32.GlobalUnlock(h)
    user32.OpenClipboard(None)
    user32.EmptyClipboard()
    user32.SetClipboardData(13, ctypes.c_void_p(h))  # CF_UNICODETEXT
    user32.CloseClipboard()
    print("clipboard set to:", text)
    sys.exit(0)

if user32.OpenClipboard(None):
    h = user32.GetClipboardData(13)
    if h:
        p = kernel32.GlobalLock(h)
        text = ctypes.wstring_at(p)
        kernel32.GlobalUnlock(h)
        print("clipboard text:", text)
    else:
        print("clipboard: no unicode text")
    user32.CloseClipboard()
