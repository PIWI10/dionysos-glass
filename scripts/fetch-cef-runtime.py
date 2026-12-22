#!/usr/bin/env python3
"""Récupère le moteur Chromium (CEF) épinglé dans pins.env, vérifie son sha256, affiche son dossier.

Le binaire est compilé avec les bindings de Dorion (CEF 146), dont l'interface est stable : il tourne
avec un CEF plus récent. Embarquer le dernier évite de livrer un Chromium aux failles connues.
"""
import hashlib
import pathlib
import shutil
import sys
import tarfile
import urllib.parse
import urllib.request

root = pathlib.Path(__file__).resolve().parent.parent
pins = dict(
    line.split("=", 1)
    for line in (root / "pins.env").read_text(encoding="utf-8").splitlines()
    if "=" in line and not line.lstrip().startswith("#")
)
name, expected = pins["CEF_ARCHIVE"].strip(), pins["CEF_SHA256"].strip()
# Nom terminé par l'architecture : bundle-cef.sh y lit celle de l'outil strip.
out = root / "src-tauri" / ".cef-runtime" / expected[:16] / "cef_linux_x86_64"

if not (out / "libcef.so").exists():
    work = out.parent
    shutil.rmtree(work.parent, ignore_errors=True)
    work.mkdir(parents=True)
    archive = work / "cef.tar"
    digest = hashlib.sha256()
    url = "https://cef-builds.spotifycdn.com/" + urllib.parse.quote(name)
    with urllib.request.urlopen(url, timeout=60) as response, archive.open("wb") as f:
        while chunk := response.read(1 << 20):
            digest.update(chunk)
            f.write(chunk)
    if digest.hexdigest() != expected:
        sys.exit(f"✗ sha256 de CEF inattendu : {digest.hexdigest()} (attendu {expected})")
    with tarfile.open(archive) as tar:
        wanted = [m for m in tar if len(p := pathlib.PurePosixPath(m.name).parts) > 1 and p[1] in ("Release", "Resources")]
        tar.extractall(work / "x", members=wanted, filter="data")
    archive.unlink()
    [top] = (work / "x").iterdir()
    # Release/ et Resources/ à plat, comme le demande CEF à l'exécution.
    shutil.copytree(top / "Resources", work / "flat")
    shutil.copytree(top / "Release", work / "flat", dirs_exist_ok=True)
    (work / "flat").rename(out)
    shutil.rmtree(work / "x")
    print(f"✓ {name.split('+chromium-')[-1].split('_')[0]} : Chromium téléchargé et vérifié", file=sys.stderr)
print(out)
