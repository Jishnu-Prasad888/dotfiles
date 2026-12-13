// Double-tap Ctrl to show a ring around the mouse pointer, for COSMIC (Wayland).
//
//   cursor-ring        register one Ctrl tap; draws when it completes a double tap
//   cursor-ring --now  draw immediately
//   cursor-ring --pos  print the pointer position and exit
//
// The pointer position comes from ext-image-copy-capture cursor sessions (no
// image is captured); the ring is a click-through wlr-layer-shell overlay.
// Positions are assumed to come from outputs that are not rotated.
#define _GNU_SOURCE
#include <cairo.h>
#include <fcntl.h>
#include <math.h>
#include <stdbool.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/file.h>
#include <sys/mman.h>
#include <time.h>
#include <unistd.h>
#include <wayland-client.h>
#include "copy-capture.h"
#include "capture-source.h"
#include "layer-shell.h"
#include "viewporter.h"
#include "xdg-output.h"

// ---- Tweak these, then run `make install` ----
#define DOUBLE_TAP_MS 400    // max gap between the two Ctrl taps
#define START_RADIUS  120.0  // logical px
#define END_RADIUS    26.0
#define LINE_WIDTH    5.0
#define SHRINK_MS     450.0
#define HOLD_MS       300.0
#define FADE_MS       250.0
#define RED 0.25
#define GREEN 0.75
#define BLUE 1.0

#define SIZE 264  // logical size of the overlay; must fit START_RADIUS
#define TOTAL_MS (SHRINK_MS + HOLD_MS + FADE_MS)
#define MAX_OUTPUTS 16
#define NBUF 3

struct output {
    struct wl_output *wl;
    struct ext_image_copy_capture_cursor_session_v1 *session;
    int mode_w, logical_w, x, y;
    bool has_pos;
};
struct buffer { struct wl_buffer *wl; cairo_surface_t *cs; bool busy; };

static struct wl_compositor *compositor;
static struct wl_shm *shm;
static struct wl_seat *seat;
static struct wp_viewporter *viewporter;
static struct zxdg_output_manager_v1 *xdg_outputs;
static struct zwlr_layer_shell_v1 *layer_shell;
static struct ext_image_copy_capture_manager_v1 *capture;
static struct ext_output_image_capture_source_manager_v1 *sources;
static struct output outputs[MAX_OUTPUTS];
static int n_outputs;

static struct output *active;
static struct wl_surface *surface;
static struct zwlr_layer_surface_v1 *layer;
static struct buffer buffers[NBUF];
static int px;  // buffer size in physical pixels
static double start_ms = -1;
static bool configured, done;

static double now_ms(void) {
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    return t.tv_sec * 1e3 + t.tv_nsec / 1e6;
}

static double scale_of(const struct output *o) {
    return o->mode_w > 0 && o->logical_w > 0 ? (double)o->mode_w / o->logical_w : 1.0;
}

static void place(void) {
    double s = scale_of(active);
    zwlr_layer_surface_v1_set_margin(layer, (int)lround(active->y / s) - SIZE / 2, 0, 0,
                                     (int)lround(active->x / s) - SIZE / 2);
}

// --- outputs ---
static void out_geometry(void *d, struct wl_output *o, int32_t x, int32_t y, int32_t w, int32_t h,
                         int32_t sp, const char *mk, const char *md, int32_t t) {}
static void out_mode(void *d, struct wl_output *o, uint32_t flags, int32_t w, int32_t h, int32_t r) {
    if (flags & WL_OUTPUT_MODE_CURRENT) ((struct output *)d)->mode_w = w;
}
static void out_done(void *d, struct wl_output *o) {}
static void out_scale(void *d, struct wl_output *o, int32_t s) {}
static const struct wl_output_listener output_listener = {
    .geometry = out_geometry, .mode = out_mode, .done = out_done, .scale = out_scale};

static void xo_pos(void *d, struct zxdg_output_v1 *o, int32_t x, int32_t y) {}
static void xo_size(void *d, struct zxdg_output_v1 *o, int32_t w, int32_t h) {
    ((struct output *)d)->logical_w = w;
}
static void xo_done(void *d, struct zxdg_output_v1 *o) {}
static void xo_str(void *d, struct zxdg_output_v1 *o, const char *s) {}
static const struct zxdg_output_v1_listener xdg_output_listener = {
    .logical_position = xo_pos, .logical_size = xo_size, .done = xo_done, .name = xo_str, .description = xo_str};

// --- pointer position ---
static void cs_enter(void *d, struct ext_image_copy_capture_cursor_session_v1 *s) {}
static void cs_leave(void *d, struct ext_image_copy_capture_cursor_session_v1 *s) {
    ((struct output *)d)->has_pos = false;
}
static void cs_position(void *d, struct ext_image_copy_capture_cursor_session_v1 *s, int32_t x, int32_t y) {
    struct output *o = d;
    o->x = x; o->y = y; o->has_pos = true;
    if (layer && o == active) place();  // applied by the next frame's commit
}
static void cs_hotspot(void *d, struct ext_image_copy_capture_cursor_session_v1 *s, int32_t x, int32_t y) {}
static const struct ext_image_copy_capture_cursor_session_v1_listener cursor_listener = {
    .enter = cs_enter, .leave = cs_leave, .position = cs_position, .hotspot = cs_hotspot};

// --- registry ---
static void reg_global(void *d, struct wl_registry *r, uint32_t name, const char *i, uint32_t v) {
#define BIND(var, iface, ver) \
    if (!strcmp(i, iface.name)) var = wl_registry_bind(r, name, &iface, v < ver ? v : ver)
    BIND(compositor, wl_compositor_interface, 4);
    BIND(shm, wl_shm_interface, 1);
    if (!seat) BIND(seat, wl_seat_interface, 1);
    BIND(viewporter, wp_viewporter_interface, 1);
    BIND(xdg_outputs, zxdg_output_manager_v1_interface, 2);
    BIND(layer_shell, zwlr_layer_shell_v1_interface, 4);
    BIND(capture, ext_image_copy_capture_manager_v1_interface, 1);
    BIND(sources, ext_output_image_capture_source_manager_v1_interface, 1);
    if (!strcmp(i, wl_output_interface.name) && n_outputs < MAX_OUTPUTS) {
        struct output *o = &outputs[n_outputs++];
        BIND(o->wl, wl_output_interface, 2);
        wl_output_add_listener(o->wl, &output_listener, o);
    }
}
static void reg_remove(void *d, struct wl_registry *r, uint32_t name) {}
static const struct wl_registry_listener registry_listener = {reg_global, reg_remove};

// --- drawing ---
static void buf_release(void *d, struct wl_buffer *b) { ((struct buffer *)d)->busy = false; }
static const struct wl_buffer_listener buffer_listener = {buf_release};

static bool make_buffers(void) {
    int stride = px * 4;
    size_t one = (size_t)stride * px, total = one * NBUF;
    int fd = memfd_create("cursor-ring", MFD_CLOEXEC);
    if (fd < 0 || ftruncate(fd, total) < 0) return false;
    unsigned char *mem = mmap(NULL, total, PROT_READ | PROT_WRITE, MAP_SHARED, fd, 0);
    if (mem == MAP_FAILED) return false;
    struct wl_shm_pool *pool = wl_shm_create_pool(shm, fd, total);
    for (int i = 0; i < NBUF; i++) {
        buffers[i].wl = wl_shm_pool_create_buffer(pool, i * one, px, px, stride, WL_SHM_FORMAT_ARGB8888);
        wl_buffer_add_listener(buffers[i].wl, &buffer_listener, &buffers[i]);
        buffers[i].cs = cairo_image_surface_create_for_data(mem + i * one, CAIRO_FORMAT_ARGB32, px, px, stride);
    }
    wl_shm_pool_destroy(pool);
    close(fd);
    return true;
}

static void paint(cairo_surface_t *cs, double t) {
    double p = fmin(t / SHRINK_MS, 1.0), eased = 1 - pow(1 - p, 3);
    double radius = START_RADIUS + (END_RADIUS - START_RADIUS) * eased;
    double alpha = fmin(t / 80.0, 1.0);
    if (t > SHRINK_MS + HOLD_MS) alpha = fmax(0, 1 - (t - SHRINK_MS - HOLD_MS) / FADE_MS);

    cairo_t *c = cairo_create(cs);
    cairo_set_operator(c, CAIRO_OPERATOR_CLEAR);
    cairo_paint(c);
    cairo_set_operator(c, CAIRO_OPERATOR_OVER);
    cairo_scale(c, (double)px / SIZE, (double)px / SIZE);
    cairo_arc(c, SIZE / 2.0, SIZE / 2.0, radius, 0, 2 * M_PI);
    // dark edge, white edge, colour: visible on any background
    cairo_set_source_rgba(c, 0, 0, 0, 0.45 * alpha);
    cairo_set_line_width(c, LINE_WIDTH + 5);
    cairo_stroke_preserve(c);
    cairo_set_source_rgba(c, 1, 1, 1, alpha);
    cairo_set_line_width(c, LINE_WIDTH + 2.5);
    cairo_stroke_preserve(c);
    cairo_set_source_rgba(c, RED, GREEN, BLUE, alpha);
    cairo_set_line_width(c, LINE_WIDTH);
    cairo_stroke(c);
    cairo_destroy(c);
    cairo_surface_flush(cs);
}

static void draw(void);
static void frame_done(void *d, struct wl_callback *cb, uint32_t t) {
    wl_callback_destroy(cb);
    draw();
}
static const struct wl_callback_listener frame_listener = {frame_done};

static void draw(void) {
    if (start_ms < 0) start_ms = now_ms();
    double t = now_ms() - start_ms;
    if (t >= TOTAL_MS) { done = true; return; }
    for (int i = 0; i < NBUF; i++) {
        if (buffers[i].busy) continue;
        paint(buffers[i].cs, t);
        buffers[i].busy = true;
        wl_surface_attach(surface, buffers[i].wl, 0, 0);
        wl_surface_damage_buffer(surface, 0, 0, px, px);
        break;
    }
    wl_callback_add_listener(wl_surface_frame(surface), &frame_listener, NULL);
    wl_surface_commit(surface);
}

static void ls_configure(void *d, struct zwlr_layer_surface_v1 *l, uint32_t serial, uint32_t w, uint32_t h) {
    zwlr_layer_surface_v1_ack_configure(l, serial);
    if (!configured) { configured = true; draw(); }
}
static void ls_closed(void *d, struct zwlr_layer_surface_v1 *l) { done = true; }
static const struct zwlr_layer_surface_v1_listener layer_listener = {ls_configure, ls_closed};

static int fail(const char *msg) { fprintf(stderr, "cursor-ring: %s\n", msg); return 1; }

static int runtime_file(const char *name) {
    const char *dir = getenv("XDG_RUNTIME_DIR");
    char path[512];
    if (!dir) return -1;
    snprintf(path, sizeof path, "%s/%s", dir, name);
    return open(path, O_RDWR | O_CREAT | O_CLOEXEC, 0600);
}

// Records this tap; true if it completes a double tap.
static bool is_double_tap(void) {
    int fd = runtime_file("cursor-ring.tap");
    if (fd < 0) return false;
    flock(fd, LOCK_EX);
    double last = 0, now = now_ms();
    if (pread(fd, &last, sizeof last, 0) != sizeof last) last = 0;
    bool hit = last > 0 && now >= last && now - last <= DOUBLE_TAP_MS;
    double next = hit ? 0 : now;
    if (pwrite(fd, &next, sizeof next, 0) != sizeof next) hit = false;
    close(fd);
    return hit;
}

int main(int argc, char **argv) {
    bool print_pos = argc > 1 && !strcmp(argv[1], "--pos");
    bool force = argc > 1 && !strcmp(argv[1], "--now");
    if (argc > 1 && !print_pos && !force) return fail("usage: cursor-ring [--now|--pos]");
    if (!print_pos && !force && !is_double_tap()) return 0;

    if (!print_pos) {  // one ring at a time; the lock is dropped on exit
        int lock = runtime_file("cursor-ring.lock");
        if (lock >= 0 && flock(lock, LOCK_EX | LOCK_NB) < 0) return 0;
    }

    struct wl_display *dpy = wl_display_connect(NULL);
    if (!dpy) return fail("cannot connect to Wayland");
    wl_registry_add_listener(wl_display_get_registry(dpy), &registry_listener, NULL);
    wl_display_roundtrip(dpy);
    if (!compositor || !shm || !seat || !viewporter || !xdg_outputs || !layer_shell || !capture || !sources)
        return fail("compositor lacks a required protocol");

    struct wl_pointer *pointer = wl_seat_get_pointer(seat);
    for (int i = 0; i < n_outputs; i++) {
        struct output *o = &outputs[i];
        zxdg_output_v1_add_listener(zxdg_output_manager_v1_get_xdg_output(xdg_outputs, o->wl), &xdg_output_listener, o);
        struct ext_image_capture_source_v1 *src =
            ext_output_image_capture_source_manager_v1_create_source(sources, o->wl);
        o->session = ext_image_copy_capture_manager_v1_create_pointer_cursor_session(capture, src, pointer);
        ext_image_copy_capture_cursor_session_v1_add_listener(o->session, &cursor_listener, o);
    }
    if (wl_display_roundtrip(dpy) < 0) return fail("Wayland protocol error");
    for (int i = 0; i < n_outputs; i++)
        if (outputs[i].has_pos) active = &outputs[i];
    if (!active) return fail("could not find the pointer");
    if (print_pos) {
        printf("output %d of %d: %d,%d px, scale %.2f\n", (int)(active - outputs) + 1, n_outputs,
               active->x, active->y, scale_of(active));
        return 0;
    }

    px = (int)lround(SIZE * scale_of(active));
    if (!make_buffers()) return fail("cannot allocate buffers");
    surface = wl_compositor_create_surface(compositor);
    struct wl_region *empty = wl_compositor_create_region(compositor);
    wl_surface_set_input_region(surface, empty);  // click-through
    wl_region_destroy(empty);
    wp_viewport_set_destination(wp_viewporter_get_viewport(viewporter, surface), SIZE, SIZE);
    layer = zwlr_layer_shell_v1_get_layer_surface(layer_shell, surface, active->wl, 3 /* overlay */, "cursor-ring");
    zwlr_layer_surface_v1_add_listener(layer, &layer_listener, NULL);
    zwlr_layer_surface_v1_set_size(layer, SIZE, SIZE);
    zwlr_layer_surface_v1_set_anchor(layer, 1 | 4 /* top | left */);
    zwlr_layer_surface_v1_set_exclusive_zone(layer, -1);
    place();
    wl_surface_commit(surface);

    alarm(5);  // never linger if the compositor stops sending frames
    while (!done && wl_display_dispatch(dpy) >= 0) {}
    if (wl_display_get_error(dpy)) return fail("Wayland protocol error");
    return 0;
}
