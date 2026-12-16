"""Build a portable Windows x64 release from the official Electron archive."""
from hashlib import sha256
from pathlib import Path
from shutil import copyfileobj
import argparse
from zipfile import ZipFile, ZIP_DEFLATED

ROOT = Path(__file__).resolve().parent
DIGEST = "5fb3a836730c6252f53240e0ba40d0d4bfad652760e8c2975331f4d3329aa025"
BASE = "One-More-Take/"


def build(runtime, html, out):
    if sha256(runtime.read_bytes()).hexdigest() != DIGEST:
        raise ValueError("Expected the official electron-v45.8.0-win32-x64.zip")
    with ZipFile(runtime) as electron, ZipFile(out, "w", compression=ZIP_DEFLATED, compresslevel=4) as package:
        for item in electron.namelist():
            if item == "resources/default_app.asar" or item.endswith("/"):
                continue
            name = "OneMoreTake.exe" if item == "electron.exe" else item
            with electron.open(item) as src, package.open(BASE+name, "w") as dest:
                copyfileobj(src, dest, length=1024*1024)
        for file in ["main.cjs", "package.json"]:
            package.write(ROOT/"desktop"/file, BASE+"resources/app/"+file)
        package.write(html, BASE+"resources/app/game.html")
        package.write(ROOT/"desktop/START.txt", BASE+"START.txt")
    with ZipFile(out) as package:
        bad = package.testzip()
        if bad:
            raise ValueError(bad)
        assert package.read(BASE+"resources/app/game.html") == html.read_bytes()
        print(f"{out}: {len(package.namelist())} entries, {out.stat().st_size} bytes")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("runtime", type=Path)
    parser.add_argument("html", type=Path)
    parser.add_argument("out", type=Path)
    args = parser.parse_args()
    build(args.runtime, args.html, args.out)
