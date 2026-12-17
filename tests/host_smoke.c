#include "vise.h"
#include <assert.h>
#include <dlfcn.h>
#include <stdio.h>
#include <string.h>

static vise_tick_fn tick_fn;
static vise_key_fn key_fn;
static int started;
static int ticks_removed;
static int keys_removed;

static void log_message(void *ctx, vise_log_level_t level, vise_str_view_t message)
{
    (void)ctx; (void)level;
    printf("%.*s\n", (int)message.len, message.data);
}
static vise_status_t capability(void *ctx, vise_str_view_t name, int32_t *present)
{
    (void)ctx; (void)name;
    *present = 1;
    return VISE_OK;
}
static vise_status_t register_tick(void *ctx, vise_tick_fn fn, void *user, vise_handle_t *out)
{
    (void)ctx; (void)user;
    tick_fn = fn;
    *out = (vise_handle_t){1, 1};
    return VISE_OK;
}
static vise_status_t unregister_tick(void *ctx, vise_handle_t h)
{
    (void)ctx;
    assert(h.id == 1);
    ++ticks_removed;
    return VISE_OK;
}
static vise_status_t register_key(void *ctx, vise_key_fn fn, void *user, vise_handle_t *out)
{
    (void)ctx; (void)user;
    key_fn = fn;
    *out = (vise_handle_t){2, 1};
    return VISE_OK;
}
static vise_status_t unregister_key(void *ctx, vise_handle_t h)
{
    (void)ctx;
    assert(h.id == 2);
    ++keys_removed;
    return VISE_OK;
}
static vise_status_t invoke(void *ctx, uint64_t hash, vise_native_ctx_v1 *call)
{
    (void)ctx;
    assert(call->size == sizeof(*call));
    call->return_count = 2;
    if (hash == UINT64_C(0x6471F11FF69D8A77)) {
        call->returns[0] = 123;
        call->returns[1] = 456;
    } else if (hash == UINT64_C(0xD1F0E9882BD42914) || hash == UINT64_C(0x8B7745B99260A055)) {
        call->returns[0] = 1;
    } else if (hash == UINT64_C(0xEDD6EAB0ADB4ABC9)) {
        assert(call->args[0] == 123 && call->args[1] == 456);
        assert(call->args[2] == UINT64_C(0xA1FE7ED0));
        ++started;
    } else if (hash == UINT64_C(0x7F07AEBCA854B5CF)) {
        call->returns[0] = started != 0;
    }
    return VISE_OK;
}

int main(int argc, char **argv)
{
    assert(argc == 2);
    void *lib = dlopen(argv[1], RTLD_NOW | RTLD_LOCAL);
    if (!lib) { fprintf(stderr, "%s\n", dlerror()); return 1; }
    vise_plugin_entry_fn init;
    vise_plugin_shutdown_fn shutdown;
    void *symbol = dlsym(lib, "vise_plugin_init");
    memcpy(&init, &symbol, sizeof(init));
    symbol = dlsym(lib, "vise_plugin_shutdown");
    memcpy(&shutdown, &symbol, sizeof(shutdown));
    assert(init && shutdown);
    vise_host_api_v1 host = {0};
    host.size = sizeof(host);
    host.abi_major = 1;
    host.abi_minor = 8;
    host.log = log_message;
    host.register_tick = register_tick;
    host.unregister_tick = unregister_tick;
    host.query_capability = capability;
    host.invoke_native = invoke;
    host.register_key = register_key;
    host.unregister_key = unregister_key;
    vise_plugin_info_v1 info = {0};
    assert(init(&host, &info) == VISE_OK);
    assert(info.abi_major == 1 && info.abi_minor == 4);
    assert(tick_fn && key_fn);
    key_fn(NULL, 'N', 1, 0);
    tick_fn(NULL, 0.016);
    assert(started == 1);
    shutdown(&host);
    assert(ticks_removed == 1 && keys_removed == 1);
    dlclose(lib);
    puts("VISE mock host smoke test passed");
    return 0;
}
