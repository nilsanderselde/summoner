"""Strict PID-locked pywinauto UIA end-to-end regression tour for Summoner GUI.

Never searches global desktop windows by title substring (which could match an IDE
window titled 'Summoner'). Every focus, keypress, visibility check, and close call
verifies `win.process_id() == proc.pid`.
"""

import os
import subprocess
import sys
import time
from pywinauto import Application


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


def assert_same_pid(win, pid: int, action: str) -> None:
    actual = win.process_id()
    if actual != pid:
        raise RuntimeError(
            f"Safety abort before {action}: window PID {actual} != summon PID {pid}"
        )


def send_key(win, pid: int, keys: str, pause_s: float = 0.2) -> None:
    assert_same_pid(win, pid, f"type_keys({keys!r})")
    win.type_keys(keys)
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
        else:
            win = None

        if win is None:
            print(f"ERROR: No visible UIA window appeared for PID {pid}", file=sys.stderr)
            return 1

        assert_same_pid(win, pid, "initial check")
        t0 = win.window_text()
        print(f"LAUNCH_OK pid={win.process_id()} title={t0!r}")

        assert_same_pid(win, pid, "set_focus")
        win.set_focus()
        time.sleep(0.2)

        # Verify focused window really belongs to our summon.exe PID before sending keys.
        assert_same_pid(win, pid, "view switch")

        # 1. View switching: Sequencer (1), Mixer (2), Devices (3), Tab cycle
        for key in ["1", "2", "3", "{TAB}", "{TAB}", "{TAB}"]:
            send_key(win, pid, key, 0.2)

        # 2. Modals: Shortcuts (F1), Lua Scripts (F2), Sample Packs & Assets (F3), History & Doctor (F4)
        for key in ["{F1}", "{ESC}", "{F2}", "{ESC}", "{F3}", "{ESC}", "{F4}", "{ESC}"]:
            send_key(win, pid, key, 0.25)

        # 3. Track & transport shortcuts + dirty title check
        send_key(win, pid, "l", 0.25)
        assert_same_pid(win, pid, "read dirty title")
        t_dirty = win.window_text()
        print(f"AFTER_LOOP_TOGGLE title={t_dirty!r}")

        send_key(win, pid, "m", 0.15)
        send_key(win, pid, "s", 0.15)
        send_key(win, pid, "^z", 0.15)
        send_key(win, pid, "^y", 0.15)

        # 4. Play brief audio & rewind
        send_key(win, pid, "{SPACE}", 0.35)
        send_key(win, pid, "{HOME}", 0.2)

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
