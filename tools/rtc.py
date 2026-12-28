"""Seul le ZIP est réutilisé. La copie vérifiée est aussi celle qu'on extrait."""
import fcntl
import hashlib
import os
import plistlib
import shutil
import subprocess
import tempfile
from pathlib import Path

digest = "34c3be7fbb40818e1f56215d58998811771692c8324d4583a1237ecc6fbaffa7"
url = "https://github.com/stasel/WebRTC/releases/download/159.0.0/WebRTC-M159.xcframework.zip"
root = Path("target/rtc").resolve()
root.mkdir(parents=True, exist_ok=True)
cache = root / "rtc.zip"
target = root / "WebRTC.xcframework"


def validate(bundle):
    with (bundle / "Info.plist").open("rb") as f:
        slices = {item["LibraryIdentifier"]: item for item in plistlib.load(f)["AvailableLibraries"]}
    for name in ("ios-arm64", "ios-x86_64_arm64-simulator", "macos-x86_64_arm64"):
        if slices[name]["LibraryPath"] != "WebRTC.framework":
            raise SystemExit("Tranche WebRTC invalide")
        framework = bundle / name / "WebRTC.framework"
        resources = framework / "Resources" if name.startswith("macos") else framework
        with (resources / "Info.plist").open("rb") as f:
            if plistlib.load(f)["CFBundleExecutable"] != "WebRTC":
                raise SystemExit("Exécutable WebRTC inattendu")
        for part in ("WebRTC", "Headers/WebRTC.h", "Modules/module.modulemap"):
            file = framework / part
            if not file.is_file() or not file.stat().st_size:
                raise SystemExit("Framework WebRTC incomplet")


with (root / ".prepare.lock").open("a") as lock, tempfile.TemporaryDirectory(dir=root) as stage:
    fcntl.flock(lock, fcntl.LOCK_EX)
    archive = Path(stage, "verified.zip")
    if cache.exists():
        shutil.copyfile(cache, archive)
    else:
        subprocess.run(["curl", "-fsSL", "--retry", "3", url, "-o", archive], check=True)
    if hashlib.sha256(archive.read_bytes()).hexdigest() != digest:
        raise SystemExit("Somme WebRTC incorrecte")
    subprocess.run(["unzip", "-q", archive, "-d", stage], check=True)
    fresh = Path(stage, target.name)
    validate(fresh)
    if not cache.exists():
        archive.replace(cache)
    old = Path(stage, "previous")
    if os.path.lexists(target):
        target.rename(old)
    try:
        fresh.rename(target)
    except OSError:
        if os.path.lexists(old):
            old.rename(target)
        raise
