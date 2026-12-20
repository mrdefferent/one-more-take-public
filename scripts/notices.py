"""Write Windows dependency notices from the locked Cargo metadata and license files."""
from pathlib import Path
import json
import subprocess

packages = json.loads(subprocess.check_output([
    "cargo", "metadata", "--locked", "--format-version=1",
    "--filter-platform=x86_64-pc-windows-gnu",
]))["packages"]
groups = {}
for package in packages:
    if not package["source"]:
        continue
    root = Path(package["manifest_path"]).parent
    files = sorted(p for p in root.iterdir() if p.is_file() and
                   p.name.upper().startswith(("LICENSE", "COPYING", "NOTICE")))
    texts = [p.read_text(errors="replace").strip() for p in files]
    key = "\n".join(line.rstrip() for line in "\n\n".join(texts).splitlines())
    groups.setdefault(key, []).append(
        f"{package['name']} {package['version']} — {package['license'] or 'see license file'}"
        f"\n{package['repository'] or 'https://crates.io/crates/'+package['name']}"
    )
with Path("THIRD-PARTY.txt").open("w", encoding="utf-8", newline="\n") as out:
    print("Сеанс окончен · Windows · Rust dependency notices", file=out)
    for terms, crates in groups.items():
        print("\n"+"-"*66, "\n".join(crates), terms, sep="\n\n", file=out)
