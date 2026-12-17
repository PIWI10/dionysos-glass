#!/usr/bin/env python3
"""Génère src-tauri/injection/vendored_shelter.js à partir de vendor/shelter-plugins/.

Le script produit intercepte fetch() AVANT le démarrage de Shelter : les plugin.json / plugin.js
des plugins Dorion sont servis depuis les copies embarquées, et tout autre téléchargement vers leurs
hôtes d'origine est refusé. Les sommes de vendor/shelter-plugins/SHA256SUMS sont vérifiées d'abord.
"""
import hashlib
import json
import pathlib
import sys

root = pathlib.Path(__file__).resolve().parent.parent
vendor = root / "vendor" / "shelter-plugins"
out = root / "src-tauri" / "injection" / "vendored_shelter.js"

files = {}
hosts = set()
for line in (vendor / "SHA256SUMS").read_text(encoding="utf-8").splitlines():
    digest, rel = line.split(maxsplit=1)
    rel = rel.removeprefix("./")
    data = (vendor / rel).read_bytes()
    if hashlib.sha256(data).hexdigest() != digest:
        sys.exit(f"✗ sha256 inattendu pour {rel}")
    host = rel.split("/", 1)[0]
    hosts.add(host)
    files["https://" + rel] = data.decode("utf-8")

js = f"""/* Généré par scripts/gen-vendored-shelter.py : ne pas modifier à la main. */
(() => {{
  const files = {json.dumps(files)};
  const hosts = {json.dumps(sorted(hosts))};
  const realFetch = window.fetch.bind(window);
  window.fetch = function (input, init) {{
    const raw = typeof input === "string" ? input : input instanceof URL ? input.href : input && input.url;
    if (raw) {{
      let url;
      try {{ url = new URL(raw, location.href); }} catch (e) {{ url = null; }}
      if (url && hosts.includes(url.hostname)) {{
        const key = url.origin + url.pathname;
        if (Object.prototype.hasOwnProperty.call(files, key)) {{
          const type = key.endsWith(".json") ? "application/json" : "text/javascript";
          return Promise.resolve(new Response(files[key], {{ status: 200, headers: {{ "content-type": type }} }}));
        }}
        console.warn("[Dionysos] téléchargement bloqué : " + key);
        return Promise.reject(new TypeError("Dionysos Glass : téléchargement bloqué " + key));
      }}
    }}
    return realFetch(input, init);
  }};
}})();
"""
out.write_text(js, encoding="utf-8", newline="\n")
print(f"✓ {len(files)} fichiers de plugins Shelter embarqués ({', '.join(sorted(hosts))})")
