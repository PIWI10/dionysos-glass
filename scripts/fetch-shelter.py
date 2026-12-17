#!/usr/bin/env python3
"""Récupère Shelter au commit épinglé dans pins.env et vérifie son sha256.

Écrit src-tauri/injection/shelter.js (embarqué dans le binaire). Ne télécharge rien si le fichier
présent a déjà la bonne empreinte. Python seul : marche sous Linux, macOS et Windows.
"""
import hashlib
import pathlib
import sys
import urllib.request

root = pathlib.Path(__file__).resolve().parent.parent
pins = dict(
    line.split("=", 1)
    for line in (root / "pins.env").read_text(encoding="utf-8").splitlines()
    if "=" in line and not line.lstrip().startswith("#")
)
commit, expected = pins["SHELTER_COMMIT"].strip(), pins["SHELTER_SHA256"].strip()
out = root / "src-tauri" / "injection" / "shelter.js"

if out.exists() and hashlib.sha256(out.read_bytes()).hexdigest() == expected:
    print(f"✓ Shelter {commit[:7]} déjà présent")
    sys.exit(0)

url = f"https://raw.githubusercontent.com/uwu/shelter-builds/{commit}/shelter.js"
with urllib.request.urlopen(url, timeout=60) as response:
    data = response.read()
digest = hashlib.sha256(data).hexdigest()
if digest != expected:
    sys.exit(f"✗ sha256 de Shelter inattendu : {digest} (attendu {expected})")
out.write_bytes(data)
print(f"✓ Shelter {commit[:7]} téléchargé et vérifié")
