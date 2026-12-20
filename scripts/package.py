"""Package a native Cargo release, also used by local cross-builds (Python 3.11+)."""
import argparse
from pathlib import Path
import re
import shutil
import tarfile
import tomllib
import zipfile

parser = argparse.ArgumentParser()
parser.add_argument("platform", choices=["Win64", "Linux64"])
parser.add_argument("--bin-dir", type=Path, default=Path("target/release"))
parser.add_argument("--tag")
args = parser.parse_args()

package = tomllib.loads(Path("Cargo.toml").read_text(encoding="utf-8"))["package"]
version = package["version"]
if args.tag and args.tag != f"v{version}":
    raise SystemExit(f"Tag {args.tag} does not match Cargo version {version}")
changes = Path("CHANGELOG.md").read_text(encoding="utf-8")
notes = re.search(rf"^## {re.escape(version)}\n(.*?)(?=^## |\Z)", changes, re.M | re.S)
if not notes or not notes[1].strip():
    raise SystemExit(f"Missing changelog for {version}")

dist = Path("dist")
folder = dist / f"Seans-Okonchen-{version}"
folder.mkdir(exist_ok=True, parents=True)
(dist / "notes.md").write_text(notes[1].strip() + "\n", encoding="utf-8")
windows = args.platform == "Win64"
ext = ".exe" if windows else ""
files = {
    f"SeansOkonchen{ext}": args.bin_dir / (package["name"] + ext),
    "CREDITS.txt": Path("assets/sfx/CREDITS.txt"),
}
for path in ["README.md", "THIRD-PARTY.txt", "assets/ofl-oswald.txt",
             "assets/text-license.txt", "assets/tex/README.md", "assets/posters/README.txt", "assets/october/CREDITS.txt"]:
    files[path] = Path(path)
for png in Path("assets/tex").glob("*.png"):
    files[png.as_posix()] = png
for model in Path("assets/models").rglob("*"):
    if model.is_file() and model.suffix.lower() in {".md", ".glb", ".gltf", ".bin", ".png", ".jpg", ".jpeg"}:
        files[model.as_posix()] = model
for name, source in files.items():
    dest = folder / name
    dest.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(source, dest)

base = dist / f"{folder.name}-{args.platform}"
if windows:
    with zipfile.ZipFile(f"{base}.zip", "w", zipfile.ZIP_DEFLATED) as archive:
        for name in files:
            archive.write(folder / name, f"{folder.name}/{name}")
else:
    (folder / "SeansOkonchen").chmod(0o755)
    with tarfile.open(f"{base}.tar.gz", "w:gz") as archive:
        for name in files:
            archive.add(folder / name, f"{folder.name}/{name}")
