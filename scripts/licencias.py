"""Reúne en LICENCIAS-TERCEROS.txt las licencias de las bibliotecas incluidas en AClicker.exe."""
import json
import re
import subprocess
from pathlib import Path

ROOT = Path(__file__).parent.parent
TARGET = "x86_64-pc-windows-msvc"
command = ["cargo", "metadata", "--format-version", "1", "--locked", "--filter-platform", TARGET]
data = json.loads(subprocess.run(command, cwd=ROOT, check=True, capture_output=True).stdout)
packages = {p["id"]: p for p in data["packages"]}
nodes = {n["id"]: n for n in data["resolve"]["nodes"]}

# Solo lo que acaba dentro del .exe: ni pruebas, ni compilación, ni macros.
included, pending = set(), [data["resolve"]["root"]]
while pending:
    current = pending.pop()
    if current in included:
        continue
    included.add(current)
    for dep in nodes[current]["deps"]:
        is_macro = any("proc-macro" in t["kind"] for t in packages[dep["pkg"]]["targets"])
        if not is_macro and any(k["kind"] is None for k in dep["dep_kinds"]):
            pending.append(dep["pkg"])
included.discard(data["resolve"]["root"])

texts, missing = {}, []
for package in sorted((packages[i] for i in included), key=lambda p: p["name"]):
    folder = Path(package["manifest_path"]).parent
    name = f"{package['name']} {package['version']} ({package['license']})"
    files = [
        f for f in sorted(folder.rglob("*"))
        if f.is_file() and re.search(r"licen[cs]e|^copying|^notice|^ofl|^ufl|^hack-regular\.txt", f.name, re.I)
        and f.suffix.lower() not in {".rs", ".html", ".py"}
    ]
    if not files:
        assert "Apache-2.0" in package["license"], name
        missing.append(f"{name}: {package['repository']}")
    for file in files:
        text = file.read_text(encoding="utf-8", errors="replace").replace("\r", "").strip()
        texts.setdefault(text, []).append(name)

line = "=" * 78
parts = ["AClicker incluye las bibliotecas siguientes. Gracias a sus autores.\n"]
for text, names in sorted(texts.items(), key=lambda item: item[1][0]):
    parts.append(f"{line}\n" + "\n".join(dict.fromkeys(names)) + f"\n{line}\n\n{text}\n")
if missing:
    note = "Su paquete no trae el texto. Se usan bajo Apache-2.0, incluida en este archivo."
    parts.append(f"{line}\n{note}\n{line}\n\n" + "\n".join(missing) + "\n")
(ROOT / "LICENCIAS-TERCEROS.txt").write_text("\n".join(parts), encoding="utf-8", newline="\n")
print(len(included), "bibliotecas,", len(texts), "textos; sin archivo:", *missing, sep="\n  ")
