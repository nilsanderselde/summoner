"""Strict PID-locked pywinauto UIA + PostMessageW end-to-end regression tour for Summoner GUI.

Never searches global desktop windows by title substring (which could match an IDE
window titled 'Summoner') and never sends global SendInput events. Every message,
focus check, visibility check, title read, and close call verifies BOTH
`win.process_id() == proc.pid` and `GetWindowThreadProcessId(hwnd) == proc.pid`.
"""

import ctypes
import os
import subprocess
import sys
import time
from pywinauto import Application

user32 = ctypes.windll.user32
WM_KEYDOWN = 0x0100
WM_KEYUP = 0x0101


def hwnd_pid(hwnd: int) -> int:
    pid_val = ctypes.c_ulong()
    user32.GetWindowThreadProcessId(hwnd, ctypes.byref(pid_val))
    return int(pid_val.value)


def get_win32_title(hwnd: int) -> str:
    buf = ctypes.create_unicode_buffer(512)
    user32.GetWindowTextW(hwnd, buf, 512)
    return buf.value


def find_pid_window(app: Application, pid: int, timeout_s: float = 15.0):
    deadline = time.time() + timeout_s
    while time.time() < deadline:
        for w in app.windows():
            try:
                if w.process_id() == pid and w.is_visible():
                    return w
            except Exception:
                continue
        time.sleep(0.25)
    return None


def assert_same_pid(win, pid: int, action: str) -> int:
    actual = win.process_id()
    if actual != pid:
        raise RuntimeError(
            f"Safety abort before {action}: UIA window PID {actual} != summon PID {pid}"
        )
    hwnd = int(win.handle)
    h_pid = hwnd_pid(hwnd)
    if h_pid != pid:
        raise RuntimeError(
            f"Safety abort before {action}: Win32 hwnd PID {h_pid} != summon PID {pid}"
        )
    return hwnd


def post_vk(win, pid: int, vk: int, pause_s: float = 0.2, label: str = "") -> None:
    desc = label or f"vk=0x{vk:02X}"
    hwnd = assert_same_pid(win, pid, f"PostMessageW({desc})")
    user32.PostMessageW(hwnd, WM_KEYDOWN, vk, 1)
    time.sleep(0.02)
    user32.PostMessageW(hwnd, WM_KEYUP, vk, 0xC0000001)
    time.sleep(pause_s)


def main() -> int:
    exe = os.path.join("target", "debug", "summon.exe")
    if not os.path.isfile(exe):
        print(f"ERROR: GUI binary not found at {exe}", file=sys.stderr)
        return 1

    proc = subprocess.Popen(
        [exe, "gui"],
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
    )
    pid = proc.pid
    print(f"SPAWNED_PID={pid}")

    try:
        app = None
        win = None
        deadline = time.time() + 15.0
        while time.time() < deadline:
            if proc.poll() is not None:
                out, err = proc.communicate(timeout=2)
                print(
                    f"ERROR: summon.exe exited early rc={proc.returncode}\n"
                    f"stdout={out.decode(errors='replace')}\n"
                    f"stderr={err.decode(errors='replace')}",
                    file=sys.stderr,
                )
                return 1
            try:
                app = Application(backend="uia").connect(process=pid)
                win = find_pid_window(app, pid, timeout_s=1.0)
                if win is not None:
                    break
            except Exception:
                win = None
                time.sleep(0.25)

        if win is None:
            print(f"ERROR: No visible UIA window appeared for PID {pid}", file=sys.stderr)
            return 1

        hwnd = assert_same_pid(win, pid, "initial check")
        t0 = win.window_text()
        t0_w32 = get_win32_title(hwnd)
        print(f"LAUNCH_OK pid={win.process_id()} hwnd={hwnd} title={t0!r}")
        if t0.endswith("*") or t0_w32.endswith("*"):
            print(
                f"ERROR: Expected clean initial title without '*', got uia={t0!r} win32={t0_w32!r}",
                file=sys.stderr,
            )
            return 1

        # 1. View switching: Sequencer (1), Mixer (2), Devices (3), Tab cycle x3
        for vk, lbl in [
            (0x31, "1"),
            (0x32, "2"),
            (0x33, "3"),
            (0x09, "TAB"),
            (0x09, "TAB"),
            (0x09, "TAB"),
        ]:
            post_vk(win, pid, vk, 0.2, lbl)

        # 2. Modals: Shortcuts (F1), Lua Scripts (F2), Assets (F3), History & Doctor (F4)
        for vk, lbl in [
            (0x70, "F1"),
            (0x1B, "ESC"),
            (0x71, "F2"),
            (0x1B, "ESC"),
            (0x72, "F3"),
            (0x1B, "ESC"),
            (0x73, "F4"),
            (0x1B, "ESC"),
        ]:
            post_vk(win, pid, vk, 0.25, lbl)

        # 3. Loop toggle & strict dirty-title assertion (both UIA and Win32)
        post_vk(win, pid, ord("L"), 0.3, "L")
        hwnd = assert_same_pid(win, pid, "read dirty title")
        t_dirty = win.window_text()
        t_dirty_w32 = get_win32_title(hwnd)
        print(f"AFTER_LOOP_TOGGLE title={t_dirty!r} win32={t_dirty_w32!r}")
        if not t_dirty.endswith("*") or not t_dirty_w32.endswith("*"):
            print(
                f"ERROR: Expected dirty '*' suffix after loop toggle, "
                f"got uia={t_dirty!r} win32={t_dirty_w32!r}",
                file=sys.stderr,
            )
            return 1

        # 4. Keys mode toggle (K on/off) & Record Arm (R on/off)
        for vk, pause_s, lbl in [
            (ord("K"), 0.25, "K_ON"),
            (ord("K"), 0.15, "K_OFF"),
            (ord("R"), 0.15, "R_ON"),
            (ord("R"), 0.15, "R_OFF"),
        ]:
            post_vk(win, pid, vk, pause_s, lbl)

        # 5. Live playback driving the Mixer FFT Spectrum, LUFS History & Phase meters
        post_vk(win, pid, 0x20, 0.2, "SPACE_PLAY")
        post_vk(win, pid, 0x32, 0.45, "MIXER_ANALYZER_LIVE")
        post_vk(win, pid, ord("M"), 0.15, "M")
        post_vk(win, pid, ord("S"), 0.15, "S")
        post_vk(win, pid, 0x20, 0.2, "SPACE_STOP")
        post_vk(win, pid, 0x24, 0.2, "HOME")

        # 6. Post-playback view cycle (Sequencer -> Mixer -> Devices -> Sequencer) & loop restore
        for vk, pause_s, lbl in [
            (0x31, 0.2, "SEQ_RETURN"),
            (0x32, 0.2, "MIXER_CHECK"),
            (0x33, 0.2, "DEVICES_CHECK"),
            (0x31, 0.2, "SEQ_FINAL"),
            (ord("L"), 0.2, "L_RESTORE"),
        ]:
            post_vk(win, pid, vk, pause_s, lbl)

        assert_same_pid(win, pid, "final visibility check")
        if not win.is_visible():
            print(f"ERROR: Window for PID {pid} lost visibility", file=sys.stderr)
            return 1

        assert_same_pid(win, pid, "close")
        win.close()
        rc = proc.wait(timeout=10)
        print(f"E2E_TOUR_OK CLOSED_CLEANLY pid={pid} rc={rc}")
        return 0 if rc == 0 else 1
    finally:
        if proc.poll() is None:
            proc.terminate()
            try:
                proc.wait(timeout=5)
            except subprocess.TimeoutExpired:
                proc.kill()


if __name__ == "__main__":
    sys.exit(main())
