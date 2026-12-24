// Faux serveur de versions, pour essayer la mise à jour automatique d'une appli installée.
//   node update-feed.mjs <paquet> [port]      (appli lancée avec DIONYSOS_UPDATE_FEED=http://127.0.0.1:<port>/latest)
// Annonce une version 99 jusqu'au téléchargement du paquet, puis une vieille version. Une nouvelle
// demande après le téléchargement prouve que l'appli remplacée a redémarré : sortie 0.
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { createServer } from "node:http";
import { basename } from "node:path";

const [, , file, port = "8099"] = process.argv;
const bytes = readFileSync(file);
const name = basename(file);
const base = `http://127.0.0.1:${port}`;
const sums = `${createHash("sha256").update(bytes).digest("hex")}  ${name}\n`;
let downloaded = false;

createServer((req, res) => {
  console.log(new Date().toISOString(), req.url, downloaded ? "(after the download)" : "");
  if (req.url === "/latest") {
    const assets = [name, "SHA256SUMS"].map((n) => ({ name: n, browser_download_url: `${base}/${n}` }));
    res.end(JSON.stringify({ tag_name: downloaded ? "glass-0.0.1" : "glass-9999.0.0", assets }));
    if (downloaded) {
      console.log("✓ updated and restarted");
      res.on("finish", () => process.exit(0));
    }
  } else if (req.url === "/SHA256SUMS") {
    res.end(sums);
  } else if (req.url === `/${name}`) {
    res.on("finish", () => (downloaded = true));
    res.end(bytes);
  } else {
    res.writeHead(404).end();
  }
}).listen(Number(port), "127.0.0.1", () => console.log("ready", name));

setTimeout(() => {
  console.error(downloaded ? "✗ package downloaded, but the app did not come back" : "✗ the app did not download the update");
  process.exit(1);
}, 180000);
