"""GTK faqat tayyor takliflarni oladi. Matn maydonining mazmuni o'qilmaydi."""
import os
import socket
import sys
import gi

gi.require_version("Gtk", "3.0")
gi.require_version("Atspi", "2.0")
gi.require_version("Gdk", "3.0")
from gi.repository import Atspi, Gdk, GLib, Gtk, Gio, GdkPixbuf

channel = socket.socket(fileno=0)
channel.setblocking(False)
parent = os.getppid()
focus = None
welcome = None
epoch = 0
introduced = False
tray = Gtk.StatusIcon.new_from_icon_name("input-keyboard")
menu = Gtk.Menu()
items = {}


def send(message):
    try:
        channel.send(message.encode())
    except BlockingIOError:
        pass


settings = Gtk.Window(title="Sozlamalar")
settings.set_resizable(False)
settings.connect("delete-event", settings.hide_on_delete)
canvas = Gtk.EventBox()
picture = Gtk.Image()
canvas.add(picture)
settings.add(canvas)
state = 0
page = 0
pending = False
rendered = None


def render(*_):
    global pending
    if pending or not settings.get_visible():
        return
    scale = min(4, settings.get_scale_factor())
    key = (state | page, scale)
    if key == rendered:
        return

    def complete(proc, result):
        global pending, rendered
        pending = False
        ok, data, _ = proc.communicate_finish(result)
        if ok and data.get_size() == 660 * 396 * 3 * scale * scale:
            pix = GdkPixbuf.Pixbuf.new_from_bytes(data, GdkPixbuf.Colorspace.RGB,
                False, 8, 660 * scale, 396 * scale, 1980 * scale)
            picture.set_from_surface(Gdk.cairo_surface_create_from_pixbuf(pix, scale, None))
            rendered = key
            render()

    proc = Gio.Subprocess.new([sys.argv[1], "--settings-frame", str(key[0]), str(scale)],
                              Gio.SubprocessFlags.STDOUT_PIPE)
    pending = True
    proc.communicate_async(None, None, complete)


def click(_, event):
    global page
    if event.button != 1:
        return
    x, y = event.x, event.y
    if 12 <= x < 174 and 83 <= y < 175 and (y-83) % 46 < 40:
        page = 16 if y >= 129 else 0
        render()
    elif 194 <= x < 652 and 76 <= y < 220 and (y-76) % 72 < 70:
        send(("power", "alphabet", "suggest", "model")[page // 8 + int(y >= 148)])


canvas.connect("button-press-event", click)
settings.connect("show", render)
settings.connect("notify::scale-factor", render)
settings.set_default_size(660, 396)


def open_settings():
    settings.show_all()
    settings.present()


for cmd, title in [("settings", "Sozlamalar…"), ("power", "Klaviatura"), ("alphabet", "Eski yozuv"),
                   ("suggest", "Takliflar"), ("model", "Til modeli"),
                   ("help", "Birinçi söz"), ("quit", "Çiqiş")]:
    item = Gtk.MenuItem(label=title)
    items[cmd] = (item, title)
    item.connect("activate", lambda _, c=cmd: intro() if c == "help" else open_settings() if c == "settings" else send(c))
    menu.append(item)
menu.show_all()
tray.connect("activate", lambda *_: send("power"))
tray.connect("popup-menu", lambda icon, button, when:
             menu.popup(None, None, Gtk.StatusIcon.position_menu, icon, button, when))
popup = Gtk.Window(type=Gtk.WindowType.POPUP)
popup.set_accept_focus(False)
popup.set_keep_above(True)
popup.set_position(Gtk.WindowPosition.CENTER)
picture_words = Gtk.Image()
popup.add(picture_words)

# Pipe I/O must not delay GTK focus heartbeats or queue stale suggestions.
import subprocess
import threading
requests = {}
condition = threading.Condition()
current = {}


def worker():
    with subprocess.Popen([sys.argv[1], "--desktop-frames"], stdin=subprocess.PIPE,
                          stdout=subprocess.PIPE) as proc:
        while True:
            with condition:
                condition.wait_for(lambda: requests)
                kind = "popup" if "popup" in requests else "journey"
                line, done = requests.pop(kind)
            proc.stdin.write(line)
            proc.stdin.flush()
            size = int.from_bytes(proc.stdout.read(4), "little")
            if not size:
                return
            data = proc.stdout.read(size)
            GLib.idle_add(done, data)


threading.Thread(target=worker, daemon=True).start()


def frame(kind, widget, width, height, args, display):
    scale = min(4, widget.get_scale_factor())
    token = current[kind] = object()

    def complete(data):
        if current.get(kind) is not token or len(data) != width * height * 3 * scale * scale:
            return
        pix = GdkPixbuf.Pixbuf.new_from_bytes(GLib.Bytes.new(data), GdkPixbuf.Colorspace.RGB,
            False, 8, width * scale, height * scale, width * scale * 3)
        widget.set_from_surface(Gdk.cairo_surface_create_from_pixbuf(pix, scale, None))
        display()

    with condition:
        requests[kind] = (f"{kind} {scale} {args}\n".encode(), complete)
        condition.notify()


def intro():
    global welcome
    if welcome:
        welcome.present()
        return
    win = welcome = Gtk.Window(title="Birinçi söz")
    win.set_resizable(False)
    box = Gtk.Fixed()
    win.add(box)
    area = Gtk.EventBox()
    image = Gtk.Image()
    area.add(image)
    area.set_size_request(800, 520)
    box.put(area, 0, 0)
    entry = Gtk.Entry()
    entry.set_size_request(452, 40)
    entry.set_no_show_all(True)
    box.put(entry, 174, 268)
    screen = 0
    still = not Gtk.Settings.get_default().get_property("gtk-enable-animations")
    began = 0

    def draw():
        tick = 2000 if still or screen in (2, 3) else min(2000, (GLib.get_monotonic_time()-began)//1000)

        def painted():
            if tick < 2000:
                GLib.timeout_add(33, advance, began)

        frame("journey", image, 800, 520, f"{state | (64 if still else 0)} {screen} {tick}", painted)

    def advance(start):
        if welcome is win and began == start:
            draw()
        return False

    def go(n):
        nonlocal screen, began
        if n > 4:
            send("seen")
            win.destroy()
            return
        screen = max(0, n)
        began = GLib.get_monotonic_time()
        entry.set_visible(screen == 2)
        if screen == 2:
            entry.grab_focus()
        draw()

    def press(_, event):
        nonlocal still
        x, y = event.x, event.y
        if event.button != 1:
            return
        if 438 <= y < 490 and 602 <= x < 766:
            go(screen + 1)
        elif 438 <= y < 490 and 24 <= x < 166:
            go(screen - 1)
        elif 680 <= x < 716 and 18 <= y < 54:
            still = not still
            go(screen)
        elif screen == 1 and 245 <= x < 555 and 274 <= y < 326:
            if (x >= 400) != bool(state & 2):
                send("alphabet")
        elif screen == 3 and 210 <= x < 590 and 216 <= y < 360:
            send(("suggest", "model", "power")[int((y-216)//48)])

    def closed(*_):
        global welcome
        current.pop("journey", None)
        welcome = None

    win.redraw_journey = draw
    win.connect("destroy", closed)
    area.connect("button-press-event", press)
    win.show_all()
    go(0)


def allowed(obj):
    try:
        states = obj.get_state_set()
        return (obj.get_role() in (Atspi.Role.TEXT, Atspi.Role.ENTRY, Atspi.Role.PARAGRAPH)
                and all(states.contains(s) for s in
                        (Atspi.StateType.FOCUSED, Atspi.StateType.EDITABLE, Atspi.StateType.SHOWING)))
    except GLib.Error:
        return False


def changed(event, *_):
    global focus, epoch
    epoch += 1
    popup.hide()
    focus = None
    send("blur")
    if event.detail1 and allowed(event.source):
        focus = event.source
        send(f"focus {epoch}")


def tick():
    global focus
    if os.getppid() != parent:
        Gtk.main_quit()
        return False
    if focus is not None:
        if allowed(focus):
            send(f"alive {epoch}")
        else:
            focus = None
            popup.hide()
            send("blur")
    return True


def position(obj):
    # Wayland oynaning joyini kompozitor orqali belgilaydi.
    if not Gdk.Display.get_default().__class__.__name__.startswith("X11"):
        return
    try:
        text = obj.get_text_iface()
        offset = text.get_caret_offset()
        rect = text.get_character_extents(max(0, offset - 1), Atspi.CoordType.SCREEN)
        if offset < 0 or not 0 < rect.height < 300:
            raise ValueError()
        x = rect.x + (rect.width if offset else 0)
        y = rect.y
        area = popup.get_display().get_monitor_at_point(x, y).get_workarea()
        if not (area.x <= x < area.x + area.width and area.y <= y < area.y + area.height):
            raise ValueError()
        size = popup.get_preferred_size()[1]
        below = y + rect.height + 6
        top = below if below + size.height <= area.y + area.height else y - size.height - 6
        popup.set_position(Gtk.WindowPosition.NONE)
        popup.move(max(area.x, min(x, area.x + area.width - size.width)), max(area.y, top))
    except (GLib.Error, AttributeError, TypeError, ValueError):
        popup.set_position(Gtk.WindowPosition.CENTER_ALWAYS)


def receive(*_):
    global introduced
    packet = None
    try:
        while True:
            packet = channel.recv(65536)
    except BlockingIOError:
        pass
    if not packet:
        return True
    fields = packet.decode().split()
    enabled, old, suggest, model, seen, revision, selected, source = map(int, fields[:8])
    global state
    previous = state
    state = enabled | old << 1 | suggest << 2 | model << 3
    render()
    if welcome and previous != state:
        welcome.redraw_journey()
    words = fields[8:]
    tray.set_from_icon_name("input-keyboard" if enabled else "process-stop")
    tray.set_tooltip_text(("Eski yozuv" if old else "Yangi yozuv") if enabled else "Öçirilgan")
    for cmd, flag in zip(("power", "alphabet", "suggest", "model"), (enabled, old, suggest, model)):
        item, title = items[cmd]
        item.set_label(("✓  " if flag else "    ") + title)
    if not seen and not introduced:
        introduced = True
        intro()
    if source == epoch and words and focus is not None and allowed(focus):
        start = (selected // 5) * 5
        rows = words[start:start + 5]

        def display():
            if source != epoch or focus is None or not allowed(focus):
                return
            picture_words.show()
            position(focus)
            popup.show_all()
            if popup.get_mapped():
                send(f"shown {revision}")

        frame("popup", picture_words, 282, 10 + 38 * len(rows),
              f"{selected-start} {' '.join(rows)}", display)
    else:
        current.pop("popup", None)
        popup.hide()
    return True


Atspi.init()
listener = Atspi.EventListener.new(changed, None)
listener.register("object:state-changed:focused")
GLib.io_add_watch(0, GLib.IO_IN, receive)
GLib.timeout_add(100, tick)
Gtk.main()
