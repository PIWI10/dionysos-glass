#!/usr/bin/env python3
"""Met pins.env à jour : derniers commits de Vencord et de Shelter (sha256 recalculé).

Écrit un résumé en Markdown dans le fichier donné en argument (vide si rien n'a changé).
Utilisé par .github/workflows/upstream-watch.yml ; les versions ne sont adoptées qu'après
compilation, contrôle de l'appli et relecture de la pull request.
"""
import hashlib
import json
import os
import pathlib
import re
import sys
import urllib.request

root = pathlib.Path(__file__).resolve().parent.parent
pins_file = root / "pins.env"


def get(url: str) -> bytes:
    headers = {"User-Agent": "dionysos-glass"}
    if url.startswith("https://api.github.com/") and os.environ.get("GH_TOKEN"):
        headers["Authorization"] = f"Bearer {os.environ['GH_TOKEN']}"
    with urllib.request.urlopen(urllib.request.Request(url, headers=headers), timeout=60) as r:
        return r.read()


def head(repo: str) -> str:
    sha = json.loads(get(f"https://api.github.com/repos/{repo}/commits/main"))["sha"]
    if not re.fullmatch(r"[0-9a-f]{40}", sha):
        sys.exit(f"✗ commit inattendu pour {repo}")
    return sha


text = pins_file.read_text(encoding="utf-8")
pin = lambda key: re.search(rf"^{key}=(.*)$", text, re.M).group(1).strip()
summary = []

for key, repo in (("VENCORD_COMMIT", "Vendicated/Vencord"), ("SHELTER_COMMIT", "uwu/shelter-builds")):
    old, new = pin(key), head(repo)
    if old == new:
        continue
    if key == "SHELTER_COMMIT":
        body = get(f"https://raw.githubusercontent.com/{repo}/{new}/shelter.js")
        digest = hashlib.sha256(body).hexdigest()
        if digest == pin("SHELTER_SHA256"):
            continue  # commit différent, même fichier
        text = re.sub(r"^SHELTER_SHA256=.*$", f"SHELTER_SHA256={digest}", text, flags=re.M)
    text = re.sub(rf"^{key}=.*$", f"{key}={new}", text, flags=re.M)
    summary.append(f"- **{repo}** : [`{old[:8]}` → `{new[:8]}`](https://github.com/{repo}/compare/{old}...{new})")

pins_file.write_text(text, encoding="utf-8", newline="\n")
pathlib.Path(sys.argv[1]).write_text("\n".join(summary), encoding="utf-8")
print("\n".join(summary) or "✓ Vencord et Shelter sont à jour")
