import sys
import tempfile
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'src'))
from settings import Settings

with tempfile.TemporaryDirectory() as folder:
    root = Path(folder)
    config = root / "mintlive/default-video"
    video = root / "langit biru & bintang.mp4"
    video.touch()
    window = Settings(config, False)
    window.show_all()
    assert not window.apply.get_sensitive()
    window.video = video
    window.refresh()
    window.save.clicked()
    assert config.read_text() == str(video)
    window = Settings(config, True)
    assert window.video == video
    window.remember.set_active(False)
    assert not window.save.get_sensitive()
    window.video = root / 'other.mp4'
    window.video.touch()
    actions = []
    window.finish = actions.append
    window.apply.clicked()
    assert actions == [b'play:' + bytes(window.video)]
    assert config.read_text() == str(video)
    video.unlink()
    window = Settings(config, False)
    assert not window.apply.get_sensitive()
    window.clear.clicked()
    assert not config.exists()
    window.video = root / 'other.mp4'
    window.refresh()
    window.finish = actions.append
    window.apply.clicked()
    assert config.read_bytes() == bytes(window.video)
    window.clear.clicked()
    assert window.video is None and (root / 'other.mp4').exists()
    print("GTK PASS")
