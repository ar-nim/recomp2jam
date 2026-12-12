/* sendinput_helper.c — Wine-side SendInput injector for the exe trace player.
 *
 * The DirectDraw canvas in OTwo.exe never sees XTEST motion; this helper
 * runs inside Wine and delivers input through the Win32 SendInput queue
 * that the canvas actually polls (see docs/wine-boot.md, Attempts 7-9).
 *
 * Every invocation prints the desktop join and the SendInput result, so a
 * silent no-op (wrong desktop, denied send) is visible in the drive log
 * instead of being mistaken for a client that ignored the input.
 *
 * Usage (one command per invocation):
 *   sendinput_helper.exe.so move X Y
 *   sendinput_helper.exe.so click X Y        # move, down, up
 *   sendinput_helper.exe.so dclick X Y       # move, then two down/up pairs
 *                                            # 120 ms apart (one process, so
 *                                            # the pair lands inside the
 *                                            # client's double-click time)
 *   sendinput_helper.exe.so press            # one down/up pair at the
 *                                            # pointer's current position,
 *                                            # with NO SetCursorPos (the
 *                                            # siclick3 shape; #240 join leg)
 *   sendinput_helper.exe.so down X Y         # move then left-down
 *   sendinput_helper.exe.so up X Y           # move then left-up
 *   sendinput_helper.exe.so key <name> down|up
 *   sendinput_helper.exe.so keymash <names> <interval_ms> <count> [hold_ms]
 *        rotate comma-separated key names, <count> taps in this one
 *        process, hold_ms (default 40) down per tap, then sleep
 *        interval_ms before the next tap (chart-time lane-tap arm)
 *   sendinput_helper.exe.so keytapsc <name> <hold_ms>
 *   sendinput_helper.exe.so keymashsc <names> <interval_ms> <count> [hold_ms]
 *        scancode variants of keytap/keymash (KEYEVENTF_SCANCODE with
 *        wScan set, wVk zero): the exe judges lanes from its buffered
 *        DirectInput keyboard (docs/gameplay.md, DIK table at file
 *        0x173290), so a virtual-key-only tap never reaches the judge
 *        (docs/captures/783596-rig-legs.md Leg 2 follow-up)
 *   sendinput_helper.exe.so type <text>
 *
 * Key names: a-z, 0-9, space, return, escape, up, down, left, right.
 * All coordinates are in the native 800x600 canvas space; SetCursorPos
 * places the pointer there before the SendInput call. `press` is the one
 * exception: the caller warps the X pointer first, so a Wine-side
 * SetCursorPos here would move it away from the hovered control.
 */
#include <windows.h>
#include <stdio.h>
#include <string.h>

/* The proven siclick3 helper settled the joined desktop before sending. */
#define PRESS_SETTLE_MS 300

static void join_game_desktop(void) {
    HDESK desk = OpenDesktopA("o2jam", 0, FALSE, MAXIMUM_ALLOWED);
    printf("opendesktop=%p err=%lu\n", (void *)desk, (unsigned long)GetLastError());
    if (desk) {
        SetLastError(0);
        BOOL joined = SetThreadDesktop(desk);
        printf("setthreaddesktop=%d err=%lu\n", joined, (unsigned long)GetLastError());
    }
    Sleep(100);
}

static void move_to(int x, int y) {
    SetCursorPos(x, y);
    Sleep(20);
}

static UINT left_down(void) {
    INPUT inp;
    ZeroMemory(&inp, sizeof(inp));
    inp.type = INPUT_MOUSE;
    inp.mi.dwFlags = MOUSEEVENTF_LEFTDOWN;
    return SendInput(1, &inp, sizeof(INPUT));
}

static UINT left_up(void) {
    INPUT inp;
    ZeroMemory(&inp, sizeof(inp));
    inp.type = INPUT_MOUSE;
    inp.mi.dwFlags = MOUSEEVENTF_LEFTUP;
    return SendInput(1, &inp, sizeof(INPUT));
}

/* One press at the pointer's current position. No cursor move: the caller
 * warped the X pointer onto the hovered row (docs/captures/t240 OPEN arm 1). */
static void press_at_pointer(void) {
    Sleep(PRESS_SETTLE_MS);
    SetLastError(0);
    UINT down = left_down();
    Sleep(150);
    UINT up = left_up();
    printf("press down=%u up=%u err=%lu\n", down, up,
           (unsigned long)GetLastError());
}

/* Set-1 scancode (DirectInput DIK code) for a key name, mirroring
 * vk_for_name's name set. Lane defaults are the exe's KEY_1..7 DIK
 * codes S=0x1f D=0x20 F=0x21 SPACE=0x39 J=0x24 K=0x25 L=0x26 (claims
 * B37, file 0x173290). Arrow keys are extended keys: the caller adds
 * KEYEVENTF_EXTENDEDKEY. Returns 0 for an unknown name. */
static WORD scan_for_name(const char *name, int *extended) {
    *extended = 0;
    if (strlen(name) == 1) {
        char c = name[0];
        if (c >= 'a' && c <= 'z') {
            static const WORD letter_scan[26] = {
                0x1e, 0x30, 0x2e, 0x20, 0x12, 0x21, 0x22, 0x23, 0x17,
                0x24, 0x25, 0x26, 0x32, 0x31, 0x18, 0x19, 0x10, 0x13,
                0x1f, 0x14, 0x16, 0x2f, 0x11, 0x2d, 0x15, 0x2c};
            return letter_scan[c - 'a'];
        }
        if (c >= '0' && c <= '9') {
            static const WORD digit_scan[10] = {
                0x0b, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a};
            return digit_scan[c - '0'];
        }
    }
    if (strcmp(name, "space") == 0) return 0x39;
    if (strcmp(name, "return") == 0) return 0x1c;
    if (strcmp(name, "escape") == 0) return 0x01;
    if (strcmp(name, "up") == 0) { *extended = 1; return 0x48; }
    if (strcmp(name, "down") == 0) { *extended = 1; return 0x50; }
    if (strcmp(name, "left") == 0) { *extended = 1; return 0x4b; }
    if (strcmp(name, "right") == 0) { *extended = 1; return 0x4d; }
    return 0;
}

/* One scancode tap: down, hold, up. Prints nothing; callers log. */
static void tap_scan(WORD scan, int extended, int hold_ms,
                     UINT *down_out, UINT *up_out) {
    INPUT inp;
    DWORD base = KEYEVENTF_SCANCODE | (extended ? KEYEVENTF_EXTENDEDKEY : 0);
    ZeroMemory(&inp, sizeof(inp));
    inp.type = INPUT_KEYBOARD;
    inp.ki.wVk = 0;
    inp.ki.wScan = scan;
    inp.ki.dwFlags = base;
    *down_out = SendInput(1, &inp, sizeof(inp));
    Sleep(hold_ms);
    inp.ki.dwFlags = base | KEYEVENTF_KEYUP;
    *up_out = SendInput(1, &inp, sizeof(inp));
}

static WORD vk_for_name(const char *name) {
    if (strlen(name) == 1) {
        char c = name[0];
        if (c >= 'a' && c <= 'z') return (WORD)(c - 'a' + 'A');
        if (c >= 'A' && c <= 'Z') return (WORD)c;
        if (c >= '0' && c <= '9') return (WORD)c;
    }
    if (strcmp(name, "space") == 0) return VK_SPACE;
    if (strcmp(name, "return") == 0) return VK_RETURN;
    if (strcmp(name, "escape") == 0) return VK_ESCAPE;
    if (strcmp(name, "up") == 0) return VK_UP;
    if (strcmp(name, "down") == 0) return VK_DOWN;
    if (strcmp(name, "left") == 0) return VK_LEFT;
    if (strcmp(name, "right") == 0) return VK_RIGHT;
    return 0;
}

int main(int argc, char **argv) {
    join_game_desktop();
    if (argc < 2) {
        fprintf(stderr, "usage: %s <move|click|dclick|press|down|up|key|keytap|keymash|keytapsc|keymashsc|type> ...\n", argv[0]);
        return 2;
    }
    if (strcmp(argv[1], "move") == 0 && argc >= 4) {
        move_to(atoi(argv[2]), atoi(argv[3]));
        printf("moved %s %s\n", argv[2], argv[3]);
        return 0;
    }
    if (strcmp(argv[1], "press") == 0) {
        press_at_pointer();
        return 0;
    }
    if (strcmp(argv[1], "down") == 0 && argc >= 4) {
        move_to(atoi(argv[2]), atoi(argv[3]));
        left_down();
        printf("down %s %s\n", argv[2], argv[3]);
        return 0;
    }
    if (strcmp(argv[1], "up") == 0 && argc >= 4) {
        move_to(atoi(argv[2]), atoi(argv[3]));
        left_up();
        printf("up %s %s\n", argv[2], argv[3]);
        return 0;
    }
    if (strcmp(argv[1], "click") == 0 && argc >= 4) {
        move_to(atoi(argv[2]), atoi(argv[3]));
        Sleep(20);
        left_down();
        Sleep(150);
        left_up();
        printf("click %s %s\n", argv[2], argv[3]);
        return 0;
    }
    if (strcmp(argv[1], "dclick") == 0 && argc >= 4) {
        int x = atoi(argv[2]), y = atoi(argv[3]);
        move_to(x, y);
        for (int pair = 0; pair < 2; pair++) {
            SetLastError(0);
            UINT down = 0, up = 0;
            INPUT inp;
            ZeroMemory(&inp, sizeof(inp));
            inp.type = INPUT_MOUSE;
            inp.mi.dwFlags = MOUSEEVENTF_LEFTDOWN;
            down = SendInput(1, &inp, sizeof(inp));
            Sleep(80);
            ZeroMemory(&inp, sizeof(inp));
            inp.type = INPUT_MOUSE;
            inp.mi.dwFlags = MOUSEEVENTF_LEFTUP;
            up = SendInput(1, &inp, sizeof(inp));
            printf("dclick pair %d down=%u up=%u err=%lu\n", pair, down, up,
                   (unsigned long)GetLastError());
            if (pair == 0) Sleep(40);
        }
        return 0;
    }
    if (strcmp(argv[1], "key") == 0 && argc >= 4) {
        WORD vk = vk_for_name(argv[2]);
        if (!vk) {
            fprintf(stderr, "unknown key %s\n", argv[2]);
            return 2;
        }
        INPUT inp;
        ZeroMemory(&inp, sizeof(inp));
        inp.type = INPUT_KEYBOARD;
        inp.ki.wVk = vk;
        if (strcmp(argv[3], "down") == 0) {
            SendInput(1, &inp, sizeof(inp));
        } else {
            inp.ki.dwFlags = KEYEVENTF_KEYUP;
            SendInput(1, &inp, sizeof(inp));
        }
        printf("key %s %s\n", argv[2], argv[3]);
        return 0;
    }
    if (strcmp(argv[1], "keytap") == 0 && argc >= 4) {
        /* One process for down+up: two `key` invocations are ~1 s apart
         * (Wine startup each), too coarse for a timed lane press. */
        WORD vk = vk_for_name(argv[2]);
        if (!vk) {
            fprintf(stderr, "unknown key %s\n", argv[2]);
            return 2;
        }
        int hold_ms = atoi(argv[3]);
        INPUT inp;
        ZeroMemory(&inp, sizeof(inp));
        inp.type = INPUT_KEYBOARD;
        inp.ki.wVk = vk;
        UINT down = SendInput(1, &inp, sizeof(inp));
        Sleep(hold_ms);
        inp.ki.dwFlags = KEYEVENTF_KEYUP;
        UINT up = SendInput(1, &inp, sizeof(inp));
        printf("keytap %s %d down=%u up=%u err=%lu\n", argv[2], hold_ms,
               down, up, (unsigned long)GetLastError());
        return 0;
    }
    if (strcmp(argv[1], "keymash") == 0 && argc >= 5) {
        /* One process for a whole tap train: spawning the helper per tap
         * costs ~1 s of Wine startup, far coarser than a chart window.
         * <names> is a comma-separated rotation ("k" or "k,k,s,d");
         * the tap period is hold_ms + interval_ms. */
        char names_buf[256];
        int interval_ms = atoi(argv[3]);
        int count = atoi(argv[4]);
        int hold_ms = argc >= 6 ? atoi(argv[5]) : 40;
        if (interval_ms < 0 || count <= 0 || hold_ms <= 0) {
            fprintf(stderr, "keymash: bad interval/count/hold\n");
            return 2;
        }
        strncpy(names_buf, argv[2], sizeof(names_buf) - 1);
        names_buf[sizeof(names_buf) - 1] = '\0';
        char *list[16];
        int n_names = 0;
        char *save = NULL;
        for (char *tok = strtok_r(names_buf, ",", &save); tok && n_names < 16;
             tok = strtok_r(NULL, ",", &save)) {
            list[n_names++] = tok;
        }
        if (n_names == 0) {
            fprintf(stderr, "keymash: no key names\n");
            return 2;
        }
        for (int tap = 0; tap < count; tap++) {
            const char *name = list[tap % n_names];
            WORD vk = vk_for_name(name);
            if (!vk) {
                fprintf(stderr, "keymash: unknown key %s\n", name);
                return 2;
            }
            INPUT inp;
            ZeroMemory(&inp, sizeof(inp));
            inp.type = INPUT_KEYBOARD;
            inp.ki.wVk = vk;
            UINT down = SendInput(1, &inp, sizeof(inp));
            Sleep(hold_ms);
            inp.ki.dwFlags = KEYEVENTF_KEYUP;
            UINT up = SendInput(1, &inp, sizeof(inp));
            if (tap % 20 == 0 || tap == count - 1) {
                printf("keymash tap %d/%d %s down=%u up=%u err=%lu\n",
                       tap, count, name, down, up, (unsigned long)GetLastError());
                fflush(stdout);
            }
            if (tap + 1 < count) Sleep(interval_ms);
        }
        printf("keymash done taps=%d interval_ms=%d hold_ms=%d\n",
               count, interval_ms, hold_ms);
        return 0;
    }
    if (strcmp(argv[1], "keytapsc") == 0 && argc >= 4) {
        /* Scancode twin of keytap: the exe's lane judge reads buffered
         * DirectInput scancodes, not virtual keys (see scan_for_name). */
        int extended = 0;
        WORD scan = scan_for_name(argv[2], &extended);
        if (!scan) {
            fprintf(stderr, "unknown key %s\n", argv[2]);
            return 2;
        }
        int hold_ms = atoi(argv[3]);
        UINT down = 0, up = 0;
        tap_scan(scan, extended, hold_ms, &down, &up);
        printf("keytapsc %s %d down=%u up=%u scan=0x%02x err=%lu\n",
               argv[2], hold_ms, down, up, scan,
               (unsigned long)GetLastError());
        return 0;
    }
    if (strcmp(argv[1], "keymashsc") == 0 && argc >= 5) {
        /* Scancode twin of keymash: one process, tap rotation, each tap
         * a KEYEVENTF_SCANCODE down/up pair (see scan_for_name). */
        char names_buf[256];
        int interval_ms = atoi(argv[3]);
        int count = atoi(argv[4]);
        int hold_ms = argc >= 6 ? atoi(argv[5]) : 40;
        if (interval_ms < 0 || count <= 0 || hold_ms <= 0) {
            fprintf(stderr, "keymashsc: bad interval/count/hold\n");
            return 2;
        }
        strncpy(names_buf, argv[2], sizeof(names_buf) - 1);
        names_buf[sizeof(names_buf) - 1] = '\0';
        char *list[16];
        int n_names = 0;
        char *save = NULL;
        for (char *tok = strtok_r(names_buf, ",", &save); tok && n_names < 16;
             tok = strtok_r(NULL, ",", &save)) {
            list[n_names++] = tok;
        }
        if (n_names == 0) {
            fprintf(stderr, "keymashsc: no key names\n");
            return 2;
        }
        for (int tap = 0; tap < count; tap++) {
            const char *name = list[tap % n_names];
            int extended = 0;
            WORD scan = scan_for_name(name, &extended);
            if (!scan) {
                fprintf(stderr, "keymashsc: unknown key %s\n", name);
                return 2;
            }
            UINT down = 0, up = 0;
            tap_scan(scan, extended, hold_ms, &down, &up);
            if (tap % 20 == 0 || tap == count - 1) {
                printf("keymashsc tap %d/%d %s down=%u up=%u scan=0x%02x err=%lu\n",
                       tap, count, name, down, up, scan,
                       (unsigned long)GetLastError());
                fflush(stdout);
            }
            if (tap + 1 < count) Sleep(interval_ms);
        }
        printf("keymashsc done taps=%d interval_ms=%d hold_ms=%d\n",
               count, interval_ms, hold_ms);
        return 0;
    }
    if (strcmp(argv[1], "type") == 0 && argc >= 3) {
        const char *text = argv[2];
        for (size_t i = 0; text[i] != '\0'; i++) {
            INPUT inp[2];
            ZeroMemory(inp, sizeof(inp));
            inp[0].type = INPUT_KEYBOARD;
            inp[0].ki.dwFlags = KEYEVENTF_UNICODE;
            inp[0].ki.wScan = (WORD)(unsigned char)text[i];
            inp[1] = inp[0];
            inp[1].ki.dwFlags = KEYEVENTF_UNICODE | KEYEVENTF_KEYUP;
            SendInput(2, inp, sizeof(INPUT));
            Sleep(20);
        }
        printf("typed %s\n", text);
        return 0;
    }
    fprintf(stderr, "unrecognised command\n");
    return 2;
}
