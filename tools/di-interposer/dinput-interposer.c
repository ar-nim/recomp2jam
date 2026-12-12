/* dinput-interposer.c — run-scoped DirectInput stand-in for the 7.55 exe (#699).
 *
 * The exe imports DirectInputCreateA only (OTwo.exe 7.55, sha256
 * 83a04541...72c823b) and reaches keyboard data through device vtable slots
 * +0x24 (GetDeviceState, 0x100 bytes) and +0x28 (GetDeviceData, 16-byte
 * records). This DLL fronts that entry point and answers both slots from
 * a scripted DIK feed; no original bytes are read or shipped here.
 *
 * Feed format is produced by the `di-interposer-feed` Rust driver:
 *   16-byte header: "O2DI1701", u32 version, u32 entry count
 *   16-byte entries: u64 Unix-ms target, u32 (DIK | pressed<<8), u32 reserved
 * All integers are little-endian. A pressed flag emits 0x80 in the state
 * byte and in the buffered record's second DWORD, matching the exe's tests.
 */
/* Wine's msvcrt headers inline printf-family calls to __stdio_common_*
 * symbols its import library does not carry; the plain imports link. */
#define _NO_CRT_STDIO_INLINE 1
#define WIN32_LEAN_AND_MEAN
#include <dinput.h>
#include <stdarg.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <windows.h>

/* Multimedia clock: the buffered stamps must ride this clock (see
 * enqueue_event). Declared locally because WIN32_LEAN_AND_MEAN
 * keeps mmsystem.h out of this build. */
DWORD WINAPI timeGetTime(void);

#define KEY_STATE_BYTES 0x100u
#define BUFFERED_RECORD_BYTES 16u
#define MAX_BUFFERED_EVENTS 16u
#define PENDING_CAPACITY 512u
#define FEED_HEADER_BYTES 16u
#define FEED_RECORD_BYTES 16u
#define FEED_MAX_ENTRIES 100000u
#define FEED_VERSION 1u
#define PRESSED_BIT 0x80u
#define WORKER_INTERVAL_MS 5u

typedef enum FeedMode {
    FEED_MODE_BOTH = 0,
    FEED_MODE_STATE = 1,
    FEED_MODE_EVENTS = 2
} FeedMode;

typedef struct FeedEntry {
    uint64_t target_ms;
    uint8_t dik;
    uint8_t pressed;
} FeedEntry;

typedef struct BufferedEvent {
    uint32_t dik;
    uint32_t flags;
    uint32_t stamp_ms;
    uint32_t sequence;
} BufferedEvent;

typedef struct ScriptedFeed {
    FeedEntry *entries;
    size_t count;
    size_t cursor;
    uint64_t origin_ms;
    BufferedEvent pending[PENDING_CAPACITY];
    size_t pending_head;
    size_t pending_count;
    uint32_t sequence;
    unsigned char key_state[KEY_STATE_BYTES];
    HANDLE notify_event;
    CRITICAL_SECTION lock;
    FeedMode mode;
    int loaded;
    int worker_started;
} ScriptedFeed;

typedef struct DeviceVtable DeviceVtable;
typedef struct ScriptedDevice {
    const DeviceVtable *vtable;
} ScriptedDevice;

struct DeviceVtable {
    HRESULT(WINAPI *query_interface)(ScriptedDevice *, REFIID, void **);
    ULONG(WINAPI *add_ref)(ScriptedDevice *);
    ULONG(WINAPI *release)(ScriptedDevice *);
    HRESULT(WINAPI *get_capabilities)(ScriptedDevice *, LPDIDEVCAPS);
    HRESULT(WINAPI *enum_objects)(ScriptedDevice *, LPDIENUMDEVICEOBJECTSCALLBACKA,
                                  LPVOID, DWORD);
    HRESULT(WINAPI *get_property)(ScriptedDevice *, REFGUID, LPDIPROPHEADER);
    HRESULT(WINAPI *set_property)(ScriptedDevice *, REFGUID, LPCDIPROPHEADER);
    HRESULT(WINAPI *acquire)(ScriptedDevice *);
    HRESULT(WINAPI *unacquire)(ScriptedDevice *);
    HRESULT(WINAPI *get_device_state)(ScriptedDevice *, DWORD, LPVOID);
    HRESULT(WINAPI *get_device_data)(ScriptedDevice *, DWORD, LPDIDEVICEOBJECTDATA,
                                     LPDWORD, DWORD);
    HRESULT(WINAPI *set_data_format)(ScriptedDevice *, LPCDIDATAFORMAT);
    HRESULT(WINAPI *set_event_notification)(ScriptedDevice *, HANDLE);
    HRESULT(WINAPI *set_cooperative_level)(ScriptedDevice *, HWND, DWORD);
    HRESULT(WINAPI *get_object_info)(ScriptedDevice *, LPDIDEVICEOBJECTINSTANCEA,
                                     DWORD, DWORD);
    HRESULT(WINAPI *get_device_info)(ScriptedDevice *, LPDIDEVICEINSTANCEA);
    HRESULT(WINAPI *run_control_panel)(ScriptedDevice *, HWND, DWORD);
    HRESULT(WINAPI *initialize)(ScriptedDevice *, HINSTANCE, DWORD, REFGUID);
    HRESULT(WINAPI *create_effect)(ScriptedDevice *, REFGUID, LPCDIEFFECT,
                                   LPDIRECTINPUTEFFECT *, LPUNKNOWN);
    HRESULT(WINAPI *enum_effects)(ScriptedDevice *, LPDIENUMEFFECTSCALLBACKA,
                                  LPVOID, DWORD);
    HRESULT(WINAPI *get_effect_info)(ScriptedDevice *, LPDIEFFECTINFOA, REFGUID);
    HRESULT(WINAPI *get_force_feedback_state)(ScriptedDevice *, LPDWORD);
    HRESULT(WINAPI *send_force_feedback_command)(ScriptedDevice *, DWORD);
    HRESULT(WINAPI *enum_created_effect_objects)(ScriptedDevice *,
        LPDIENUMCREATEDEFFECTOBJECTSCALLBACK, LPVOID, DWORD);
    HRESULT(WINAPI *escape)(ScriptedDevice *, LPDIEFFESCAPE);
    HRESULT(WINAPI *poll)(ScriptedDevice *);
    HRESULT(WINAPI *send_device_data)(ScriptedDevice *, DWORD,
                                      LPCDIDEVICEOBJECTDATA, LPDWORD, DWORD);
    HRESULT(WINAPI *enum_effects_in_file)(ScriptedDevice *, LPCSTR,
                                          LPDIENUMEFFECTSINFILECALLBACK, LPVOID, DWORD);
    HRESULT(WINAPI *write_effect_to_file)(ScriptedDevice *, LPCSTR, DWORD,
                                          LPDIFILEEFFECT, DWORD);
};

typedef struct DirectInputVtable {
    HRESULT(WINAPI *query_interface)(LPDIRECTINPUTA, REFIID, void **);
    ULONG(WINAPI *add_ref)(LPDIRECTINPUTA);
    ULONG(WINAPI *release)(LPDIRECTINPUTA);
    HRESULT(WINAPI *create_device)(LPDIRECTINPUTA, REFGUID,
                                   LPDIRECTINPUTDEVICEA *, LPUNKNOWN);
    HRESULT(WINAPI *enum_devices)(LPDIRECTINPUTA, DWORD, LPDIENUMDEVICESCALLBACKA,
                                  LPVOID, DWORD);
    HRESULT(WINAPI *get_device_status)(LPDIRECTINPUTA, REFGUID);
    HRESULT(WINAPI *run_control_panel)(LPDIRECTINPUTA, HWND, DWORD);
    HRESULT(WINAPI *initialize)(LPDIRECTINPUTA, HINSTANCE, DWORD);
    HRESULT(WINAPI *find_device)(LPDIRECTINPUTA, REFGUID, LPCSTR, LPGUID);
} DirectInputVtable;

typedef struct ScriptedDirectInput {
    const DirectInputVtable *vtable;
} ScriptedDirectInput;

typedef char device_state_slot_is_plus_0x24[
    (offsetof(DeviceVtable, get_device_state) == 0x24) ? 1 : -1];
typedef char device_data_slot_is_plus_0x28[
    (offsetof(DeviceVtable, get_device_data) == 0x28) ? 1 : -1];
typedef char device_create_slot_is_plus_0x0c[
    (offsetof(DirectInputVtable, create_device) == 0x0c) ? 1 : -1];
typedef char buffered_record_is_16_bytes[
    (sizeof(BufferedEvent) == BUFFERED_RECORD_BYTES) ? 1 : -1];

static ScriptedFeed scripted_feed;
static ScriptedDevice keyboard_device;
static ScriptedDevice mouse_device;
static ScriptedDirectInput direct_input_object;
static const DeviceVtable device_vtable;
static const DirectInputVtable direct_input_vtable;

static uint64_t read_le64(const unsigned char *bytes) {
    uint64_t value = 0;
    for (unsigned int index = 8; index > 0; index--) {
        value = (value << 8) | bytes[index - 1];
    }
    return value;
}

static uint32_t read_le32(const unsigned char *bytes) {
    uint32_t value = 0;
    for (unsigned int index = 4; index > 0; index--) {
        value = (value << 8) | bytes[index - 1];
    }
    return value;
}

static uint64_t divide_by_10000(uint64_t value) {
    uint64_t quotient = 0;
    uint64_t remainder = 0;
    for (unsigned int bit = 64; bit > 0; bit--) {
        remainder = (remainder << 1) | ((value >> (bit - 1)) & 1u);
        if (remainder >= 10000u) {
            remainder -= 10000u;
            quotient |= 1ULL << (bit - 1);
        }
    }
    return quotient;
}

static uint64_t unix_milliseconds(void) {
    FILETIME file_time;
    GetSystemTimeAsFileTime(&file_time);
    uint64_t ticks = ((uint64_t)file_time.dwHighDateTime << 32) |
                     file_time.dwLowDateTime;
    return divide_by_10000(ticks) - 11644473600000ULL;
}

/* Opt-in load logging (off by default): DI_INTERPOSER_LOG names the
 * file (a Windows path such as the runner's winepath conversion).
 * Unset or empty means no file is opened and di_log returns at once.
 * Lines are flushed per call so a stall mid-setup still leaves the
 * last completed call on disk. Logging only: no return values change. */
/* Mutable copies: a few pooled string literals in this PE build
 * ("(unset)", the detach line) read back shifted by four bytes
 * through vfprintf on this host; char arrays in .data print exact. */
static char di_unset_message[] = "(unset)";
static char di_detach_message[] = "DllMain PROCESS_DETACH";
static FILE *di_log_file;
static CRITICAL_SECTION di_log_lock;
static int di_log_lock_ready;
static int di_log_tried;
static int di_log_enabled;

static void di_log(const char *format, ...) {
    if (!di_log_lock_ready) {
        return;
    }
    EnterCriticalSection(&di_log_lock);
    if (!di_log_tried) {
        const char *path = getenv("DI_INTERPOSER_LOG");
        di_log_tried = 1;
        if (path != NULL && *path != '\0') {
            di_log_file = fopen(path, "a");
            di_log_enabled = di_log_file != NULL;
        }
    }
    if (di_log_enabled && di_log_file != NULL) {
        va_list args;
        va_start(args, format);
        fprintf(di_log_file, "[%llu] ",
                (unsigned long long)unix_milliseconds());
        vfprintf(di_log_file, format, args);
        fputc('\n', di_log_file);
        fflush(di_log_file);
        va_end(args);
    }
    LeaveCriticalSection(&di_log_lock);
}

static void format_guid(REFGUID guid, char *buffer, size_t size) {
    (void)size;
    if (guid == NULL) {
        sprintf(buffer, "(null)");
        return;
    }
    /* DIPROP_* property ids arrive as MAKEDIPROP(n): a small integer
     * cast to REFGUID, not a GUID struct (the exe's buffer-size
     * SetProperty passes DIPROP_BUFFERSIZE == (REFGUID)1). Printing
     * those without dereferencing keeps the log from faulting. */
    if ((uintptr_t)guid < 0x1000) {
        sprintf(buffer, "diprop(%lu)", (unsigned long)guid);
        return;
    }
    sprintf(buffer, "%08lx-%04x-%04x-%02x%02x-%02x%02x%02x%02x%02x%02x",
            (unsigned long)guid->Data1, guid->Data2, guid->Data3,
            guid->Data4[0], guid->Data4[1], guid->Data4[2], guid->Data4[3],
            guid->Data4[4], guid->Data4[5], guid->Data4[6], guid->Data4[7]);
}

static FeedMode configured_mode(void) {
    const char *name = getenv("DI_INTERPOSER_MODE");
    if (name != NULL && strcmp(name, "state") == 0) {
        return FEED_MODE_STATE;
    }
    if (name != NULL && strcmp(name, "events") == 0) {
        return FEED_MODE_EVENTS;
    }
    return FEED_MODE_BOTH;
}

static int read_feed_entries(const char *path, FeedEntry **out_entries,
                             size_t *out_count) {
    FILE *file = fopen(path, "rb");
    if (file == NULL) {
        return 0;
    }
    unsigned char header[FEED_HEADER_BYTES];
    int ok = fread(header, 1, sizeof header, file) == sizeof header &&
             memcmp(header, "O2DI1701", 8) == 0 &&
             read_le32(header + 8) == FEED_VERSION;
    uint32_t count = ok ? read_le32(header + 12) : 0;
    ok = ok && count > 0 && count <= FEED_MAX_ENTRIES;
    FeedEntry *entries = ok ? malloc((size_t)count * sizeof *entries) : NULL;
    if (entries == NULL) {
        fclose(file);
        return 0;
    }
    unsigned char record[FEED_RECORD_BYTES];
    size_t loaded = 0;
    while (ok && loaded < count &&
           fread(record, 1, sizeof record, file) == sizeof record) {
        uint32_t code = read_le32(record + 8);
        uint8_t dik = (uint8_t)(code & 0xffu);
        if (dik == 0 || (dik & PRESSED_BIT) != 0) {
            ok = 0;
            break;
        }
        entries[loaded].target_ms = read_le64(record);
        entries[loaded].dik = dik;
        entries[loaded].pressed = (uint8_t)((code >> 8) & 1u);
        loaded++;
    }
    ok = ok && loaded == count;
    fclose(file);
    if (!ok) {
        free(entries);
        return 0;
    }
    *out_entries = entries;
    *out_count = loaded;
    return 1;
}

static void signal_notification(ScriptedFeed *feed) {
    if (feed->notify_event != NULL && feed->pending_count > 0) {
        SetEvent(feed->notify_event);
    }
}

static void enqueue_event(ScriptedFeed *feed, const FeedEntry *entry,
                          uint64_t now_ms) {
    if (feed->pending_count == PENDING_CAPACITY) {
        return;
    }
    size_t slot = (feed->pending_head + feed->pending_count) % PENDING_CAPACITY;
    BufferedEvent *event = &feed->pending[slot];
    event->dik = entry->dik;
    event->flags = entry->pressed ? PRESSED_BIT : 0;
    /* Buffered stamps must ride the multimedia clock: the exe's
     * Playing keydown judge (FUN_00576540, file 0x176540) discards
     * every ring event stamped before its song-start value (a
     * timeGetTime() reading latched at chart start), so a stamp
     * counted from the feed origin lands below that gate and all
     * drained taps vanish. Anchor the scripted target offset on
     * the current timeGetTime() reading: spacing between entries
     * stays exactly as scripted, the clock matches the builtin. */
    event->stamp_ms = (uint32_t)((int64_t)timeGetTime() +
                                 ((int64_t)entry->target_ms -
                                  (int64_t)now_ms));
    /* First-stamp witness for the stopped-state clock compare: the
     * log prefix (unix ms) and stamp_ms (multimedia ms) are read in
     * the same enqueue, so one line carries both clocks at one
     * instant. Logging only; the stamp form is unchanged. */
    static int first_stamp_logged;
    if (!first_stamp_logged) {
        first_stamp_logged = 1;
        di_log("feed first stamp_ms=%lu target_ms=%llu now_ms=%llu",
               (unsigned long)event->stamp_ms,
               (unsigned long long)entry->target_ms,
               (unsigned long long)now_ms);
    }
    event->sequence = feed->sequence++;
    feed->pending_count++;
    signal_notification(feed);
}

static void apply_due_entries(ScriptedFeed *feed, uint64_t now) {
    if (!feed->loaded) {
        return;
    }
    EnterCriticalSection(&feed->lock);
    while (feed->cursor < feed->count &&
           feed->entries[feed->cursor].target_ms <= now) {
        FeedEntry *entry = &feed->entries[feed->cursor];
        feed->key_state[entry->dik] = entry->pressed ? PRESSED_BIT : 0;
        if (feed->mode != FEED_MODE_STATE) {
            enqueue_event(feed, entry, now);
        }
        feed->cursor++;
    }
    LeaveCriticalSection(&feed->lock);
}

static int feed_failure_logged;
static void load_scripted_feed(void) {
    scripted_feed.mode = configured_mode();
    const char *path = getenv("DI_INTERPOSER_SCHEDULE");
    if (path == NULL || *path == '\0') {
        return;
    }
    FeedEntry *entries = NULL;
    size_t count = 0;
    if (!read_feed_entries(path, &entries, &count)) {
        if (!feed_failure_logged) {
            feed_failure_logged = 1;
            di_log("feed load failed path=%s (retrying)", path);
        }
        return;
    }
    scripted_feed.entries = entries;
    scripted_feed.count = count;
    scripted_feed.origin_ms = entries[0].target_ms;
    scripted_feed.loaded = 1;
    di_log("feed loaded count=%lu origin_ms=%llu schedule=%s",
           (unsigned long)count,
           (unsigned long long)scripted_feed.origin_ms, path);
}

/* The exe's input thread (FUN_00544ca0, file 0x144ca0) blocks in
 * WaitForMultipleObjects on the notification event and only then calls
 * GetDeviceData/GetDeviceState, so a feed written after boot (the drive
 * writes it on the first 4014 tick) would never be picked up if loading
 * waited for a poll. The worker therefore runs from process start,
 * retries the file until it appears, and signals the event as entries
 * come due. Evidence ev_3b04ec0e3562b73def34a6b9f0cb66287a7875d4018b68dfe213e7a9ff2b75f5. */
static DWORD WINAPI feed_worker(LPVOID unused) {
    (void)unused;
    for (;;) {
        if (!scripted_feed.loaded) {
            load_scripted_feed();
        }
        apply_due_entries(&scripted_feed, unix_milliseconds());
        Sleep(WORKER_INTERVAL_MS);
    }
    return 0;
}

static void start_feed_worker(void) {
    if (scripted_feed.worker_started ||
        scripted_feed.mode == FEED_MODE_STATE) {
        return;
    }
    scripted_feed.worker_started = 1;
    HANDLE thread = CreateThread(NULL, 0, feed_worker, NULL, 0, NULL);
    if (thread != NULL) {
        CloseHandle(thread);
    }
}

/* The feed epoch is known only after the song clock starts, so the file may
 * not exist when DirectInputCreateA runs. The worker retries the load;
 * polls also nudge it once via load_scripted_feed above. */
static void load_feed_when_available(void) {
    if (!scripted_feed.loaded) {
        load_scripted_feed();
    }
    start_feed_worker();
}

static HRESULT WINAPI device_query_interface(ScriptedDevice *device,
                                             REFIID iid, void **out) {
    char guid[64];
    format_guid(iid, guid, sizeof guid);
    di_log("Device.QueryInterface device=%s iid=%s",
           device == &keyboard_device ? "keyboard" : "other", guid);
    if (out == NULL) {
        return DIERR_INVALIDPARAM;
    }
    *out = device;
    return DI_OK;
}

static ULONG WINAPI device_add_ref(ScriptedDevice *device) {
    (void)device;
    return 1;
}

static ULONG WINAPI device_release(ScriptedDevice *device) {
    (void)device;
    return 0;
}

/* Each unused vtable slot keeps the exact DirectInput signature: stdcall
 * callees must pop the same argument bytes the exe pushes. */
static HRESULT WINAPI accept_flags(ScriptedDevice *, DWORD) { return DI_OK; }
static int device_caps_polls;
static HRESULT WINAPI accept_device_caps(ScriptedDevice *, LPDIDEVCAPS) {
    if (++device_caps_polls <= 5) {
        di_log("Device.GetDeviceCapabilities poll=%d", device_caps_polls);
    }
    return DI_OK;
}
static HRESULT WINAPI accept_object_enum(ScriptedDevice *,
    LPDIENUMDEVICEOBJECTSCALLBACKA, LPVOID, DWORD) { return DI_OK; }
static int device_property_polls;
static HRESULT WINAPI accept_property(ScriptedDevice *, REFGUID property,
                                      LPDIPROPHEADER value) {
    if (++device_property_polls <= 5) {
        char guid[64];
        format_guid(property, guid, sizeof guid);
        di_log("Device.GetProperty poll=%d guid=%s size=%lu",
               device_property_polls, guid,
               value == NULL ? 0UL : (unsigned long)value->dwSize);
    }
    return DI_OK;
}
static HRESULT WINAPI accept_data_format(ScriptedDevice *, LPCDIDATAFORMAT format) {
    di_log("Device.SetDataFormat size=%lu obj_size=%lu objects=%lu data_size=%lu flags=0x%lx",
           format == NULL ? 0UL : (unsigned long)format->dwSize,
           format == NULL ? 0UL : (unsigned long)format->dwObjSize,
           format == NULL ? 0UL : (unsigned long)format->dwNumObjs,
           format == NULL ? 0UL : (unsigned long)format->dwDataSize,
           format == NULL ? 0UL : (unsigned long)format->dwFlags);
    return DI_OK;
}
static HRESULT WINAPI accept_window_flags(ScriptedDevice *, HWND, DWORD) {
    return DI_OK;
}
static HRESULT WINAPI set_cooperative_level(ScriptedDevice *, HWND window,
                                            DWORD flags) {
    di_log("Device.SetCooperativeLevel hwnd=%p flags=0x%lx",
           (void *)window, (unsigned long)flags);
    return DI_OK;
}
static int device_acquire_polls;
static HRESULT WINAPI device_acquire(ScriptedDevice *device) {
    if (++device_acquire_polls <= 5) {
        di_log("Device.Acquire poll=%d device=%s", device_acquire_polls,
               device == &keyboard_device ? "keyboard" : "other");
    }
    return DI_OK;
}
static HRESULT WINAPI device_unacquire(ScriptedDevice *device) {
    (void)device;
    return DI_OK;
}
static int device_poll_polls;
static HRESULT WINAPI device_poll(ScriptedDevice *device) {
    if (++device_poll_polls <= 5) {
        di_log("Device.Poll poll=%d device=%s", device_poll_polls,
               device == &keyboard_device ? "keyboard" : "other");
    }
    return DI_OK;
}
static HRESULT WINAPI accept_object_info(ScriptedDevice *,
    LPDIDEVICEOBJECTINSTANCEA, DWORD, DWORD) { return DI_OK; }
static HRESULT WINAPI accept_device_info(ScriptedDevice *, LPDIDEVICEINSTANCEA) {
    return DI_OK;
}
static HRESULT WINAPI accept_initialize(ScriptedDevice *, HINSTANCE, DWORD,
                                        REFGUID) { return DI_OK; }
static HRESULT WINAPI accept_create_effect(ScriptedDevice *, REFGUID, LPCDIEFFECT,
    LPDIRECTINPUTEFFECT *, LPUNKNOWN) { return DI_OK; }
static HRESULT WINAPI accept_enum_effects(ScriptedDevice *,
    LPDIENUMEFFECTSCALLBACKA, LPVOID, DWORD) { return DI_OK; }
static HRESULT WINAPI accept_effect_info(ScriptedDevice *, LPDIEFFECTINFOA,
                                         REFGUID) { return DI_OK; }
static HRESULT WINAPI accept_force_state(ScriptedDevice *, LPDWORD) {
    return DI_OK;
}
static HRESULT WINAPI accept_created_effects(ScriptedDevice *,
    LPDIENUMCREATEDEFFECTOBJECTSCALLBACK, LPVOID, DWORD) { return DI_OK; }
static HRESULT WINAPI accept_escape(ScriptedDevice *, LPDIEFFESCAPE) {
    return DI_OK;
}
static HRESULT WINAPI accept_send_device_data(ScriptedDevice *, DWORD,
    LPCDIDEVICEOBJECTDATA, LPDWORD, DWORD) { return DI_OK; }
static HRESULT WINAPI accept_effects_in_file(ScriptedDevice *, LPCSTR,
    LPDIENUMEFFECTSINFILECALLBACK, LPVOID, DWORD) { return DI_OK; }
static HRESULT WINAPI accept_write_effect(ScriptedDevice *, LPCSTR, DWORD,
    LPDIFILEEFFECT, DWORD) { return DI_OK; }

/* The mouse device is state-polled by the exe main loop (16-byte
 * DIMOUSESTATE). The drive's clicks arrive as host pointer motion
 * plus button transitions; with the builtin DI those reach the exe
 * as relative deltas and button bits, and UI activation (the planet
 * emblem that triggers the 03E8 auth) keys off them. Mirror that
 * from the host pointer: GetCursorPos deltas (first poll only
 * initializes the origin) and GetAsyncKeyState button bits. */
static LONG mouse_last_x;
static LONG mouse_last_y;
static int mouse_origin_ready;
static int mouse_state_polls;

static void fill_mouse_state(unsigned char *destination, DWORD copied) {
    LONG dx = 0;
    LONG dy = 0;
    unsigned char buttons = 0;
    POINT cursor;
    if (GetCursorPos(&cursor)) {
        if (!mouse_origin_ready) {
            mouse_last_x = cursor.x;
            mouse_last_y = cursor.y;
            mouse_origin_ready = 1;
        } else {
            dx = cursor.x - mouse_last_x;
            dy = cursor.y - mouse_last_y;
            mouse_last_x = cursor.x;
            mouse_last_y = cursor.y;
        }
    }
    if (GetAsyncKeyState(VK_LBUTTON) & 0x8000) {
        buttons |= 0x80;
    }
    if (GetAsyncKeyState(VK_RBUTTON) & 0x8000) {
        buttons |= 0x40;
    }
    if (GetAsyncKeyState(VK_MBUTTON) & 0x8000) {
        buttons |= 0x20;
    }
    if (++mouse_state_polls <= 5) {
        di_log("Device.MouseState poll=%d dx=%ld dy=%ld buttons=0x%02x",
               mouse_state_polls, (long)dx, (long)dy, buttons);
    }
    unsigned char state[16];
    memset(state, 0, sizeof state);
    memcpy(state, &dx, sizeof dx);
    memcpy(state + 4, &dy, sizeof dy);
    state[12] = buttons;
    DWORD count = copied < (DWORD)sizeof state ? copied : (DWORD)sizeof state;
    memcpy(destination, state, count);
    if (copied > count) {
        memset(destination + count, 0, copied - count);
    }
}

static int device_state_polls;
static HRESULT WINAPI get_device_state(ScriptedDevice *device, DWORD size,
                                       LPVOID destination) {
    if (++device_state_polls <= 5) {
        di_log("Device.GetDeviceState poll=%d device=%s size=%lu", device_state_polls,
               device == &keyboard_device ? "keyboard" : "other",
               (unsigned long)size);
    }
    if (destination == NULL || size == 0) {
        return DIERR_INVALIDPARAM;
    }
    /* Drive feed progress from every state poll, mouse included: the
     * main loop polls mouse state continuously, including during
     * Playing, while the keyboard thread parks on the notification
     * event. If the worker thread ever stalls in the exe context
     * (surv1: feed never loaded, no drain during Playing), the next
     * mouse poll loads, applies due entries, and signals the event. */
    load_feed_when_available();
    apply_due_entries(&scripted_feed, unix_milliseconds());
    DWORD copied = size < KEY_STATE_BYTES ? size : KEY_STATE_BYTES;
    unsigned char *bytes = destination;
    if (device != &keyboard_device) {
        fill_mouse_state(bytes, copied);
        return DI_OK;
    }
    load_feed_when_available();
    apply_due_entries(&scripted_feed, unix_milliseconds());
    EnterCriticalSection(&scripted_feed.lock);
    for (DWORD index = 0; index < copied; index++) {
        bytes[index] = scripted_feed.key_state[index];
    }
    LeaveCriticalSection(&scripted_feed.lock);
    return DI_OK;
}

static DWORD drain_events(LPDIDEVICEOBJECTDATA destination, DWORD capacity) {
    if (destination == NULL || capacity == 0) {
        return 0;
    }
    DWORD written = 0;
    EnterCriticalSection(&scripted_feed.lock);
    while (written < capacity && scripted_feed.pending_count > 0) {
        BufferedEvent *event =
            &scripted_feed.pending[scripted_feed.pending_head];
        scripted_feed.pending_head =
            (scripted_feed.pending_head + 1) % PENDING_CAPACITY;
        scripted_feed.pending_count--;
        destination[written].dwOfs = event->dik;
        destination[written].dwData = event->flags;
        destination[written].dwTimeStamp = event->stamp_ms;
        destination[written].dwSequence = event->sequence;
        written++;
    }
    signal_notification(&scripted_feed);
    LeaveCriticalSection(&scripted_feed.lock);
    return written;
}

static int device_data_polls;
static HRESULT WINAPI get_device_data(ScriptedDevice *device, DWORD record_size,
                                      LPDIDEVICEOBJECTDATA destination,
                                      LPDWORD in_out, DWORD flags) {
    (void)device;
    if (++device_data_polls <= 5) {
        di_log("Device.GetDeviceData poll=%d record_size=%lu capacity=%lu flags=0x%lx",
               device_data_polls, (unsigned long)record_size,
               in_out == NULL ? 0UL : (unsigned long)*in_out,
               (unsigned long)flags);
    }
    if (in_out == NULL || record_size < BUFFERED_RECORD_BYTES ||
        (destination == NULL && *in_out > 0)) {
        return DIERR_INVALIDPARAM;
    }
    if (device != &keyboard_device) {
        /* Buffered records are the keyboard feed; draining them into
         * a mouse read would steal lane events from the keyboard
         * thread. The exe polls mouse state instead. */
        *in_out = 0;
        return DI_OK;
    }
    load_feed_when_available();
    apply_due_entries(&scripted_feed, unix_milliseconds());
    DWORD capacity = *in_out;
    if (capacity > MAX_BUFFERED_EVENTS) {
        capacity = MAX_BUFFERED_EVENTS;
    }
    *in_out = drain_events(destination, capacity);
    if (*in_out > 0) {
        di_log("Device.GetDeviceData drained=%lu poll=%d",
               (unsigned long)*in_out, device_data_polls);
    }
    return DI_OK;
}

static HRESULT WINAPI set_event_notification(ScriptedDevice *device,
                                             HANDLE event) {
    (void)device;
    di_log("Device.SetEventNotification event=%p", (void *)event);
    EnterCriticalSection(&scripted_feed.lock);
    scripted_feed.notify_event = event;
    LeaveCriticalSection(&scripted_feed.lock);
    return DI_OK;
}

static HRESULT WINAPI set_property(ScriptedDevice *device, REFGUID property,
                                   LPCDIPROPHEADER value) {
    (void)device;
    {
        char guid[64];
        format_guid(property, guid, sizeof guid);
        di_log("Device.SetProperty guid=%s size=%lu how=%lu", guid,
               value == NULL ? 0UL : (unsigned long)value->dwSize,
               value == NULL ? 0UL : (unsigned long)value->dwHow);
    }
    return DI_OK;
}

static const DeviceVtable device_vtable = {
    device_query_interface,
    device_add_ref,
    device_release,
    accept_device_caps,
    accept_object_enum,
    accept_property,
    set_property,
    device_acquire,
    device_unacquire,
    get_device_state,
    get_device_data,
    accept_data_format,
    set_event_notification,
    set_cooperative_level,
    accept_object_info,
    accept_device_info,
    accept_window_flags,
    accept_initialize,
    accept_create_effect,
    accept_enum_effects,
    accept_effect_info,
    accept_force_state,
    accept_flags,
    accept_created_effects,
    accept_escape,
    device_poll,
    accept_send_device_data,
    accept_effects_in_file,
    accept_write_effect
};

static HRESULT WINAPI direct_input_query_interface(LPDIRECTINPUTA object,
                                                   REFIID iid, void **out) {
    (void)object;
    {
        char guid[64];
        format_guid(iid, guid, sizeof guid);
        di_log("DirectInput.QueryInterface iid=%s", guid);
    }
    if (out == NULL) {
        return DIERR_INVALIDPARAM;
    }
    *out = &direct_input_object;
    return DI_OK;
}

static ULONG WINAPI direct_input_add_ref(LPDIRECTINPUTA object) {
    (void)object;
    return 1;
}

static ULONG WINAPI direct_input_release(LPDIRECTINPUTA object) {
    (void)object;
    return 0;
}

static HRESULT WINAPI accept_enum_devices(LPDIRECTINPUTA, DWORD,
    LPDIENUMDEVICESCALLBACKA, LPVOID, DWORD) { return DI_OK; }
static HRESULT WINAPI accept_device_status(LPDIRECTINPUTA, REFGUID) {
    return DI_OK;
}
static HRESULT WINAPI accept_direct_input_window(LPDIRECTINPUTA, HWND, DWORD) {
    return DI_OK;
}
static HRESULT WINAPI accept_direct_input_init(LPDIRECTINPUTA, HINSTANCE, DWORD) {
    return DI_OK;
}
static HRESULT WINAPI accept_find_device(LPDIRECTINPUTA, REFGUID, LPCSTR, LPGUID) {
    return DI_OK;
}

static ScriptedDevice *device_for_guid(REFGUID guid) {
    if (guid != NULL && guid->Data1 == 0x6f1d2b61) {
        return &keyboard_device;
    }
    return &mouse_device;
}

static HRESULT WINAPI create_device(LPDIRECTINPUTA object, REFGUID guid,
                                    LPDIRECTINPUTDEVICEA *out, LPUNKNOWN outer) {
    (void)object;
    (void)outer;
    {
        char guid_text[64];
        format_guid(guid, guid_text, sizeof guid_text);
        di_log("DirectInput.CreateDevice guid=%s device=%s", guid_text,
               device_for_guid(guid) == &keyboard_device ? "keyboard" : "other");
    }
    if (out == NULL) {
        return DIERR_INVALIDPARAM;
    }
    *out = (LPDIRECTINPUTDEVICEA)device_for_guid(guid);
    return DI_OK;
}

static const DirectInputVtable direct_input_vtable = {
    direct_input_query_interface,
    direct_input_add_ref,
    direct_input_release,
    create_device,
    accept_enum_devices,
    accept_device_status,
    accept_direct_input_window,
    accept_direct_input_init,
    accept_find_device
};

static void initialize_objects(void) {
    keyboard_device.vtable = &device_vtable;
    mouse_device.vtable = &device_vtable;
    direct_input_object.vtable = &direct_input_vtable;
}

BOOL WINAPI DllMain(HINSTANCE instance, DWORD reason, LPVOID unused) {
    (void)instance;
    (void)unused;
    if (reason == DLL_PROCESS_ATTACH) {
        InitializeCriticalSection(&scripted_feed.lock);
        InitializeCriticalSection(&di_log_lock);
        di_log_lock_ready = 1;
        initialize_objects();
        di_log("DllMain PROCESS_ATTACH (this DLL was loaded)");
    } else if (reason == DLL_PROCESS_DETACH) {
        di_log(di_detach_message);
        if (di_log_file != NULL) {
            fclose(di_log_file);
            di_log_file = NULL;
        }
        DeleteCriticalSection(&di_log_lock);
        di_log_lock_ready = 0;
        DeleteCriticalSection(&scripted_feed.lock);
        free(scripted_feed.entries);
        scripted_feed.entries = NULL;
    }
    return TRUE;
}

HRESULT WINAPI DirectInputCreateA(
    HINSTANCE instance, DWORD version, LPDIRECTINPUTA *out, LPUNKNOWN outer) {
    (void)outer;
    {
        const char *schedule = getenv("DI_INTERPOSER_SCHEDULE");
        const char *mode = getenv("DI_INTERPOSER_MODE");
        di_log("DirectInputCreateA entry instance=%p version=0x%lx schedule=%s mode=%s",
               (void *)instance, (unsigned long)version,
               schedule != NULL ? schedule : di_unset_message,
               mode != NULL ? mode : di_unset_message);
    }
    /* Clock anchor for the starter-anchored feed epoch: the unix
     * and multimedia readings back to back at boot, so the drive
     * can derive unix_ms - timeGetTime() in this boot BEFORE any
     * feed entry is enqueued. The feed-first-stamp line below
     * carries the same pair only after the first entry enqueues,
     * which is after the feed epoch must already be written; the
     * anchor pair (offset = now_ms - stamp_ms) is the early form
     * of that witness. Logging only. */
    {
        static int clock_anchor_logged;
        if (!clock_anchor_logged) {
            DWORD stamp_ms;
            uint64_t now_ms;
            clock_anchor_logged = 1;
            stamp_ms = timeGetTime();
            now_ms = unix_milliseconds();
            di_log("feed clock anchor stamp_ms=%lu now_ms=%llu",
                   (unsigned long)stamp_ms,
                   (unsigned long long)now_ms);
        }
    }
    if (out == NULL) {
        return DIERR_INVALIDPARAM;
    }
    *out = (LPDIRECTINPUTA)&direct_input_object;
    if (!scripted_feed.loaded) {
        load_scripted_feed();
    }
    start_feed_worker();
    return DI_OK;
}
