"""Rejouer les préparations sur une copie du ZIP, jamais sur le cache de travail."""
import hashlib
import shutil
import subprocess
import tempfile
from pathlib import Path

project = Path(__file__).resolve().parents[1]
subprocess.run([project / "tools/rtc.sh"], check=True)
with tempfile.TemporaryDirectory() as tmp:
    root = Path(tmp)
    cache = root / "target/rtc"
    cache.mkdir(parents=True)
    shutil.copyfile(project / "target/rtc/rtc.zip", cache / "rtc.zip")
    (root / "tools").mkdir()
    for script in (project / "tools").glob("rtc.*"):
        shutil.copy(script, root / "tools")
    prepare = root / "tools/rtc.sh"
    framework = cache / "WebRTC.xcframework"

    def manifest():
        return {p.relative_to(framework): p.readlink() if p.is_symlink() else
                hashlib.sha256(p.read_bytes()).digest() if p.is_file() else None
                for p in framework.rglob("*")}

    subprocess.run([prepare], check=True)
    expected = manifest()
    subprocess.run([prepare], check=True)
    assert manifest() == expected
    (framework / "Info.plist").unlink()
    (framework / "residu").touch()
    jobs = [subprocess.Popen([prepare]) for _ in range(2)]
    assert [p.wait() for p in jobs] == [0, 0]
    assert manifest() == expected
    (cache / "rtc.zip").write_bytes(b"invalide")
    assert subprocess.run([prepare]).returncode != 0
    assert manifest() == expected
