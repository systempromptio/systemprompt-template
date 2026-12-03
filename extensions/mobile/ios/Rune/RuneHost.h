// The C ABI of extensions/ui/hosts/ios (crate systemprompt-ui-ios), as the
// Swift shell calls it. Hand-written to match src/abi.rs, src/abi_text.rs,
// src/abi_out.rs, src/abi_phone.rs, src/phone.rs, src/facts.rs, src/bridge.rs,
// src/files.rs and src/spike.rs; every call is made on the main thread.

#ifndef RUNE_HOST_H
#define RUNE_HOST_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

typedef struct SpHost SpHost;

typedef struct SpHostConfig {
    void *layer;            // CAMetalLayer *
    float width;            // points
    float height;           // points
    float scale;            // screen scale
    bool dark;
    void (*wake)(void *ctx); // called from any thread when Rune wants a frame
    void *wake_ctx;
} SpHostConfig;

typedef struct SpFrame {
    bool drew;
    bool animating;
    double wake_after;      // seconds to the next timer, negative for none
    uint64_t cpu_us;
    uint32_t focus_generation;
    bool focus_moved;
    bool editable;
    bool secure;
    bool multiline;
    bool search;
} SpFrame;

typedef struct SpTouch {
    uint64_t id;
    uint8_t phase;          // 0 began, 1 moved, 2 ended, 3 cancelled
    float x;
    float y;
    double time;            // UITouch.timestamp
} SpTouch;

typedef struct SpRect {
    float x;
    float y;
    float width;
    float height;
} SpRect;

void sp_ui_prewarm(bool metal);
SpHost *sp_ui_spike_create(const SpHostConfig *config);
// What the shell reads off the device for the instance, each NUL-terminated
// UTF-8: UIDevice.systemVersion, UIDevice.name, CFBundleShortVersionString.
typedef struct SpPhoneFacts {
    const char *os_version;
    const char *device_name;
    const char *app_version;
} SpPhoneFacts;

SpHost *sp_ui_phone_create(const SpHostConfig *config, const char *data_dir, const SpPhoneFacts *facts);
void sp_ui_phone_open_url(const char *url);
// The app went to the background (false) or came back (true); the phone's
// mobile core pauses and reopens its live streams. A no-op on the spike.
void sp_ui_phone_presence(SpHost *host, bool foreground);

// What the phone asked of the device since the last call: 1 the push token,
// 2 a pairing scan, 4 start dictation, 8 stop dictation, 16 the notification
// permission, 32 the system's notification settings, 64 a file to pick.
uint32_t sp_ui_phone_take_requests(void);
// The theme the phone draws in: -1 follows the system, 0 light, 1 dark.
int8_t sp_ui_phone_theme(void);
void sp_ui_phone_push_token(const char *hex);
// A scanned code, or null when the camera was refused or there is none.
void sp_ui_phone_pairing_scanned(const char *code);
// The scanner ended with no code: refused when the camera was refused or
// there is none, otherwise the person closed it.
void sp_ui_phone_pairing_closed(bool refused);
// kind: 0 words so far, 1 settled words, 2 nothing heard, 3 not available,
// 4 no permission.
void sp_ui_phone_dictation(uint8_t kind, const char *text);
// 0 granted, 1 not asked yet, 2 denied.
void sp_ui_phone_push_permission(uint8_t permission);
void sp_ui_phone_open_route(const char *route);
// The largest file a pick may hand over, in bytes; asked before any is read.
uint64_t sp_ui_phone_file_limit(void);
// A picked file: its name, its MIME type (empty when unknown) and its bytes.
void sp_ui_phone_file_picked(const char *name, const char *mime, const uint8_t *bytes, size_t len);
// The pick ended with no file: 0 the picker was closed, 1 the file is over
// the limit, 2 it could not be read.
void sp_ui_phone_file_pick_ended(uint8_t reason);
// The text the phone copied since the last call, for the pasteboard; null
// when there is none.
char *sp_ui_phone_take_copy(SpHost *host);
char *sp_ui_last_error(void);
void sp_ui_string_free(char *text);
void sp_ui_host_free(SpHost *host);

void sp_ui_frame(SpHost *host, SpFrame *out);
void sp_ui_resize(SpHost *host, float width, float height, float scale);
void sp_ui_touch(SpHost *host, const SpTouch *touch);
void sp_ui_insert_text(SpHost *host, const char *text);
void sp_ui_delete_backward(SpHost *host);
void sp_ui_set_marked_text(SpHost *host, const char *text, uint32_t location, uint32_t length);
void sp_ui_unmark_text(SpHost *host);
void sp_ui_paste(SpHost *host, const char *text);

char *sp_ui_focus_key(SpHost *host);
char *sp_ui_focused_text(SpHost *host, uint32_t *selection);
bool sp_ui_focus_rects(SpHost *host, SpRect *field, SpRect *caret);
char *sp_ui_a11y_snapshot(SpHost *host, bool *changed);
bool sp_ui_a11y_action(SpHost *host, uint32_t index, uint8_t action, const char *value);

void sp_ui_set_dark(SpHost *host, bool dark);
void sp_ui_set_reduced_motion(SpHost *host, bool reduced);
void sp_ui_set_safe_area(SpHost *host, float top, float right, float bottom, float left);
void sp_ui_set_keyboard_inset(SpHost *host, float points);
void sp_ui_set_keyboard_motion(SpHost *host, double duration, int64_t curve);
uint32_t sp_ui_take_haptics(SpHost *host, uint8_t *out, uint32_t capacity);
char *sp_ui_take_urls(SpHost *host);

// The web pane over the Drive's page slot after a frame. state: 0 none
// (remove the pane), 1 hidden (keep its page loaded), 2 shown at frame, in
// the surface's points. document changes when another page is to be loaded.
typedef struct SpPane {
    uint8_t state;
    uint64_t document;
    SpRect frame;
    float opacity;
} SpPane;

void sp_ui_pane(SpHost *host, SpPane *out);
// The document the pane loads: the rendered page with its content security
// policy as the first meta of its head. Null when there is no page.
char *sp_ui_pane_document(SpHost *host);

#endif
