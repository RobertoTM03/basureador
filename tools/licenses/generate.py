"""Genera THIRD_PARTY_LICENSES.txt con los avisos de todo lo que va dentro del .exe.

Uso: python tools/licenses/generate.py
Requiere cargo y haber hecho `npm install` en tools/docview y tools/viewer3d.
"""
import json
import re
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TARGET = "x86_64-pc-windows-msvc"
NAMES = re.compile(r"^(licen[sc]e|copying|notice|copyright|unlicense)", re.I)


MIT = """Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated
documentation files (the "Software"), to deal in the Software without restriction, including without limitation the
rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit
persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the
Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE
WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR
COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR
OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE."""

# El cargador de WebView2 (del SDK de Microsoft) se enlaza dentro del .exe a través de webview2-com-sys.
WEBVIEW2 = """Copyright (C) Microsoft Corporation. All rights reserved.

Redistribution and use in source and binary forms, with or without modification, are permitted provided that the
following conditions are met:

   * Redistributions of source code must retain the above copyright notice, this list of conditions and the following
     disclaimer.
   * Redistributions in binary form must reproduce the above copyright notice, this list of conditions and the
     following disclaimer in the documentation and/or other materials provided with the distribution.
   * The name of Microsoft Corporation, or the names of its contributors may not be used to endorse or promote products
     derived from this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES,
INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY,
WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE."""


def run(*args: str) -> str:
    return subprocess.run(args, cwd=ROOT, check=True, capture_output=True, text=True, encoding="utf-8").stdout


def license_texts(folder: Path) -> list[str]:
    files = sorted(p for p in folder.iterdir() if NAMES.match(p.name))
    out = []
    for p in files:
        for f in sorted(p.rglob("*")) if p.is_dir() else [p]:
            if f.is_file():
                out.append(f"--- {f.name} ---\n{f.read_text(encoding='utf-8', errors='replace').strip()}")
    return out


def crates():
    meta = json.loads(run("cargo", "metadata", "--format-version", "1", "--filter-platform", TARGET))
    by_id = {f"{p['name']} {p['version']}": p for p in meta["packages"]}
    # Solo dependencias normales: las de compilación y pruebas no se distribuyen.
    tree = run("cargo", "tree", "--target", TARGET, "-e", "normal", "--prefix", "none", "--format", "{p}")
    used = set()
    for line in tree.splitlines():
        parts = line.split()
        if len(parts) >= 2 and "(proc-macro)" not in line:
            used.add(f"{parts[0]} {parts[1].removeprefix('v')}")
    used.discard(next(k for k in by_id if k.startswith("basureador ")))
    for key in sorted(used):
        p = by_id[key]
        yield key, p.get("license") or "ver texto", p.get("repository") or "", Path(p["manifest_path"]).parent


def npm_packages():
    seen = {}
    for project in ("viewer3d", "docview"):
        base = ROOT / "tools" / project
        top = json.loads((base / "package.json").read_text(encoding="utf-8"))["dependencies"]
        pending = [(n, base) for n in top if n != "esbuild"]  # esbuild solo compila
        while pending:
            name, parent = pending.pop()
            folder = base / "node_modules" / name
            if not folder.is_dir():
                raise SystemExit(f"Falta {name}: ejecuta `npm install` en tools/{project}")
            pkg = json.loads((folder / "package.json").read_text(encoding="utf-8"))
            key = f"{name} {pkg['version']}"
            if key in seen:
                continue
            repo = pkg.get("repository") or pkg.get("homepage") or ""
            repo = repo.get("url", "") if isinstance(repo, dict) else repo
            seen[key] = (str(pkg.get("license", "ver texto")), repo, folder)
            pending += [(n, base) for n in pkg.get("dependencies", {})]
    for key in sorted(seen):
        yield (key, *seen[key])


def main() -> None:
    out = [
        "AVISOS DE TERCEROS - Basureador",
        "",
        "basureador.exe incluye los componentes siguientes, cada uno bajo su propia licencia.",
        "Archivo generado con tools/licenses/generate.py.",
    ]
    missing = []
    for title, items in (("BIBLIOTECAS DE JAVASCRIPT", npm_packages()), ("CRATES DE RUST", crates())):
        out += ["", "#" * 78, title, "#" * 78]
        for name, lic, repo, folder in items:
            texts = license_texts(folder)
            if not texts:
                missing.append(f"{name} ({lic})")
            out += ["", "=" * 78, name, f"Licencia: {lic}", repo, "=" * 78, ""]
            if not texts and lic == "MIT":
                note = "El paquete no incluye el archivo de licencia. Texto estándar MIT:"
                texts = ["\n\n".join([note, f"Copyright (c) autores de {name.split()[0]}", MIT])]
            out += texts or [f"El paquete no incluye el archivo de licencia; se distribuye bajo {lic}."]
    out += ["", "=" * 78, "Microsoft Edge WebView2 Loader", "=" * 78, "", WEBVIEW2]
    (ROOT / "THIRD_PARTY_LICENSES.txt").write_text("\n".join(out) + "\n", encoding="utf-8")
    print("Sin texto de licencia:", len(missing))
    for m in missing:
        print("  ", m)


if __name__ == "__main__":
    main()
