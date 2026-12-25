"""One-shot settings dialog. Playback continues in Rust after GTK exits."""
import os
import sys
import tempfile
from pathlib import Path

import gi
gi.require_version("Gtk", "3.0")
from gi.repository import Gtk, Pango


class Settings(Gtk.Window):
    def __init__(self, config, active):
        super().__init__(title="Pengaturan MintLive")
        self.config = config
        self.video = None
        self.set_default_size(500, -1)
        self.set_position(Gtk.WindowPosition.CENTER)
        self.set_icon_name("preferences-desktop-wallpaper")
        self.connect("destroy", lambda *_: Gtk.main_quit() if Gtk.main_level() else None)
        box = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=14, margin=22)
        self.add(box)
        title = Gtk.Label(xalign=0)
        title.set_markup('<span size="x-large" weight="bold">Video wallpaper</span>')
        box.add(title)
        box.add(Gtk.Label(label="Pilih video lokal untuk latar desktop Anda.", xalign=0))
        row = Gtk.Box(spacing=12)
        box.add(row)
        self.name = Gtk.Label(xalign=0, hexpand=True, max_width_chars=32)
        self.name.set_ellipsize(Pango.EllipsizeMode.MIDDLE)
        row.add(self.name)
        row.add(self.button("Pilih video…", self.choose))
        self.remember = Gtk.CheckButton(label="Putar otomatis saat MintLive dibuka")
        self.remember.set_active(True)
        box.add(self.remember)
        self.note = Gtk.Label(xalign=0, wrap=True, max_width_chars=52)
        box.add(self.note)
        bar = Gtk.Box(spacing=8)
        box.add(bar)
        self.clear = self.button("Hapus default", self.reset)
        bar.add(self.clear)
        self.apply = self.button("Simpan & putar", self.play)
        self.apply.get_style_context().add_class("suggested-action")
        bar.pack_end(self.apply, False, False, 0)
        self.save = self.button("Simpan", self.save_only)
        bar.pack_end(self.save, False, False, 0)
        self.remember.connect("toggled", self.refresh)
        if active:
            box.add(Gtk.Separator())
            controls = Gtk.Box(spacing=8)
            controls.add(Gtk.Label(label="Wallpaper aktif", xalign=0, hexpand=True))
            controls.add(self.button("Jeda / lanjutkan", lambda *_: self.finish(b"pause")))
            controls.add(self.button("Hentikan", lambda *_: self.finish(b"stop")))
            box.add(controls)
        if config.is_file():
            self.video = Path(os.fsdecode(config.read_bytes()))
        self.refresh()

    @staticmethod
    def button(text, callback):
        button = Gtk.Button(label=text)
        button.connect("clicked", callback)
        return button

    def refresh(self, *_):
        valid = bool(self.video and self.video.is_file() and os.access(self.video, os.R_OK))
        remember = self.remember.get_active()
        self.name.set_text(self.video.name if self.video else "Belum ada video")
        self.name.set_tooltip_text(str(self.video) if self.video else None)
        self.apply.set_label("Simpan & putar" if remember else "Putar sekali")
        self.apply.set_sensitive(valid)
        self.save.set_sensitive(valid and remember)
        self.clear.set_sensitive(self.config.is_file())
        if self.video and not valid:
            note = "Video tidak ditemukan atau tidak dapat dibaca. Pilih video lain."
        elif remember:
            note = "Simpan untuk pembukaan berikutnya, atau langsung putar sekarang."
        else:
            note = "Putar sekali tidak mengubah video default yang tersimpan."
        self.note.set_text(note)

    def choose(self, *_):
        dialog = Gtk.FileChooserDialog(title="Pilih video", transient_for=self,
                                       action=Gtk.FileChooserAction.OPEN)
        dialog.add_buttons("Batal", Gtk.ResponseType.CANCEL, "Pilih", Gtk.ResponseType.OK)
        videos = Gtk.FileFilter()
        videos.set_name("Video dan GIF")
        videos.add_mime_type("video/*")
        videos.add_mime_type("image/gif")
        dialog.add_filter(videos)
        if self.video and self.video.parent.is_dir():
            dialog.set_current_folder(str(self.video.parent))
        if dialog.run() == Gtk.ResponseType.OK:
            self.video = Path(dialog.get_filename())
            self.refresh()
        dialog.destroy()

    def store(self):
        if not self.video or not self.video.is_file() or not os.access(self.video, os.R_OK):
            self.refresh()
            return False
        try:
            self.config.parent.mkdir(mode=0o700, parents=True, exist_ok=True)
            with tempfile.NamedTemporaryFile(dir=self.config.parent, delete=False) as tmp:
                tmp.write(os.fsencode(self.video))
            os.replace(tmp.name, self.config)
            return True
        except OSError as error:
            self.note.set_text(str(error))
            return False

    def reset(self, *_):
        try:
            self.config.unlink(missing_ok=True)
        except OSError as error:
            self.note.set_text(str(error))
            return
        self.video = None
        self.refresh()
        self.note.set_text("Default dihapus. File video dan pemutaran saat ini tidak berubah.")

    def save_only(self, *_):
        if self.store():
            self.destroy()

    def play(self, *_):
        if not self.remember.get_active() or self.store():
            self.finish(b"play:" + os.fsencode(self.video))

    def finish(self, message):
        sys.stdout.buffer.write(message)
        self.destroy()


if __name__ == "__main__":
    window = Settings(Path(sys.argv[1]), sys.argv[2] == "active")
    window.show_all()
    Gtk.main()
