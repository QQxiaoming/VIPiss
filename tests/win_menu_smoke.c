#include "vise.h"
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <windows.h>

typedef void (*change_fn)(void *, int32_t);
typedef struct {
    uint32_t size;
    uint16_t major, minor;
    void *submenu, *unregister_submenu, *action, *toggle, *unregister_item;
    void *set_toggle, *is_open, *integer;
} menu_api;

#ifdef MOCK_MENU
static change_fn callbacks[7];
static void *users[7];
static int initial[7], count, removed;

static int reg_sub(const char *id, const char *title, const char *desc, uint64_t *out) {
    assert(strcmp(id, "vipiss") == 0 && strcmp(title, "VIPiss") == 0);
    (void)desc;
    *out = 100;
    return 0;
}
static int unreg_sub(uint64_t h) { assert(h == 100); ++removed; return 0; }
static int unreg_item(uint64_t h) { assert(h >= 1 && h <= 7); ++removed; return 0; }
static int add(int value, change_fn cb, void *user, uint64_t *out) {
    assert(count < 7);
    initial[count] = value;
    callbacks[count] = cb;
    users[count] = user;
    *out = ++count;
    return 0;
}
static int reg_toggle(const char *page, const char *label, const char *desc, int value,
                      change_fn cb, void *user, uint64_t *out) {
    (void)page; (void)label; (void)desc;
    return add(value, cb, user, out);
}
static int reg_int(const char *page, const char *label, const char *desc, int value,
                   int min, int max, int step, change_fn cb, void *user, uint64_t *out) {
    (void)page; (void)label; (void)desc;
    assert(min == 1 && max == 254 && step == 1);
    return add(value, cb, user, out);
}
__declspec(dllexport) const menu_api *vise_menu_get_ext_v1(void) {
    static menu_api api = {sizeof(api), 1, 2, reg_sub, unreg_sub, NULL, reg_toggle,
                           unreg_item, NULL, NULL, reg_int};
    return &api;
}
__declspec(dllexport) void mock_change(int index, int value) { callbacks[index](users[index], value); }
__declspec(dllexport) int mock_initial(int index) { return initial[index]; }
__declspec(dllexport) int mock_count(void) { return count; }
__declspec(dllexport) int mock_removed(void) { return removed; }
__declspec(dllexport) void mock_reset(void) { count = removed = 0; }
#else
static vise_tick_fn tick;
static void log_message(void *ctx, vise_log_level_t level, vise_str_view_t msg) {
    (void)ctx; (void)level; printf("%.*s\n", (int)msg.len, msg.data);
}
static vise_status_t capability(void *ctx, vise_str_view_t name, int32_t *present) {
    (void)ctx;
    *present = !(name.len == 7 && memcmp(name.data, "natives", 7) == 0);
    return VISE_OK;
}
static vise_status_t reg_tick(void *ctx, vise_tick_fn fn, void *user, vise_handle_t *out) {
    (void)ctx; (void)user; tick = fn; *out = (vise_handle_t){1, 1}; return VISE_OK;
}
static vise_status_t reg_key(void *ctx, vise_key_fn fn, void *user, vise_handle_t *out) {
    (void)ctx; (void)fn; (void)user; *out = (vise_handle_t){2, 1}; return VISE_OK;
}
static vise_status_t unreg(void *ctx, vise_handle_t h) { (void)ctx; (void)h; return VISE_OK; }
static vise_status_t invoke(void *ctx, uint64_t hash, vise_native_ctx_v1 *call) {
    (void)ctx; (void)hash; (void)call; assert(0); return VISE_OK;
}
int main(void) {
    vise_host_api_v1 host = {0};
    host.size = sizeof(host); host.abi_major = 1; host.abi_minor = 8;
    host.log = log_message; host.query_capability = capability; host.invoke_native = invoke;
    host.register_tick = reg_tick; host.unregister_tick = unreg;
    host.register_key = reg_key; host.unregister_key = unreg;
    HMODULE plugin = LoadLibraryA("VIPiss.asi");
    assert(plugin);
    vise_plugin_entry_fn init = (vise_plugin_entry_fn)GetProcAddress(plugin, "vise_plugin_init");
    vise_plugin_shutdown_fn shutdown = (vise_plugin_shutdown_fn)GetProcAddress(plugin, "vise_plugin_shutdown");
    vise_plugin_info_v1 info = {0};
    assert(init && shutdown && init(&host, &info) == VISE_OK);
    assert(info.name.len == 6 && memcmp(info.name.data, "VIPiss", 6) == 0);
    tick(NULL, 0.016);
    HMODULE menu = LoadLibraryA("vise-menu.asi");
    assert(menu);
    void (*change)(int, int) = (void (*)(int, int))GetProcAddress(menu, "mock_change");
    int (*initial)(int) = (int (*)(int))GetProcAddress(menu, "mock_initial");
    int (*count)(void) = (int (*)(void))GetProcAddress(menu, "mock_count");
    int (*removed)(void) = (int (*)(void))GetProcAddress(menu, "mock_removed");
    void (*reset)(void) = (void (*)(void))GetProcAddress(menu, "mock_reset");
    assert(change && initial && count && removed && reset && count() == 0);
    for (int i = 0; i < 120; ++i) tick(NULL, 0.016);
    assert(count() == 7 && initial(0) == 78 && initial(1) == 0);
    change(0, 123);
    tick(NULL, 0.016);
    change(1, 1);
    shutdown(&host);
    assert(removed() == 8);
    FreeLibrary(plugin);
    change(1, 0);
    reset();
    plugin = LoadLibraryA("VIPiss.asi");
    assert(plugin && init(&host, &info) == VISE_OK);
    tick(NULL, 0.016);
    assert(count() == 7 && initial(0) == 123 && initial(1) == 1);
    shutdown(&host);
    assert(removed() == 8);
    FreeLibrary(plugin);
    FreeLibrary(menu);
    puts("Windows VISE Menu smoke test passed");
    return 0;
}
#endif
