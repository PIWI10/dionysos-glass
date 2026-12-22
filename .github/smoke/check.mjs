// Smoke test de Dionysos Glass, appli installée et lancée avec un port de débogage (CDP).
//   node check.mjs <port> <capture.png>
// Attend la page Discord, vérifie Shelter, le Vencord embarqué, le plugin témoin, le thème glass
// et les API WebRTC, enregistre une capture (page de connexion : aucune donnée personnelle).
// SMOKE_LINUX=1 ajoute les contrôles des bugs d'appel déjà corrigés (interface Tailscale factice en
// 100.64.0.0/10 attendue) et la frappe des accents (xdotool, clavier fr).
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { isIP } from "node:net";

const [, , port = "9222", shot = "smoke.png"] = process.argv;
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

async function page() {
  for (let i = 0; i < 90; i++) {
    try {
      const list = await (await fetch(`http://127.0.0.1:${port}/json`)).json();
      const p = list.find((t) => t.type === "page" && /discord\.com/.test(t.url));
      if (p) return p;
    } catch {}
    await sleep(2000);
  }
  throw new Error("no Discord page on the debugging port after 180 s");
}

function client(url) {
  const ws = new WebSocket(url);
  let id = 0;
  const pending = new Map();
  ws.onmessage = (m) => {
    const d = JSON.parse(m.data);
    if (pending.has(d.id)) {
      pending.get(d.id)(d);
      pending.delete(d.id);
    }
  };
  const ready = new Promise((r) => (ws.onopen = r));
  const call = (method, params = {}) =>
    new Promise((r) => {
      const i = ++id;
      pending.set(i, r);
      ws.send(JSON.stringify({ id: i, method, params }));
    });
  return { ready, call, close: () => ws.close() };
}

const target = await page();
const c = client(target.webSocketDebuggerUrl);
await c.ready;

const probe = `(() => ({
  url: location.href,
  userAgent: navigator.userAgent,
  shelter: typeof window.shelter === "object",
  vencord: typeof window.Vencord === "object",
  vencordPlugins: window.Vencord ? Object.keys(Vencord.Plugins.plugins).length : 0,
  witnessPlugin: !!window.__DIONYSOS_VENCORD__,
  glassTheme: getComputedStyle(document.documentElement).getPropertyValue("--dg-accent").trim(),
  RTCPeerConnection: typeof RTCPeerConnection,
  RTCRtpScriptTransform: typeof RTCRtpScriptTransform,
  getDisplayMedia: !!(navigator.mediaDevices && navigator.mediaDevices.getDisplayMedia),
}))()`;

let result = {};
for (let i = 0; i < 45; i++) {
  const r = await c.call("Runtime.evaluate", { expression: probe, returnByValue: true });
  result = r.result?.result?.value ?? {};
  if (result.vencord && result.shelter && result.witnessPlugin && result.glassTheme) break;
  await sleep(2000);
}

// La capture attend la page de connexion (rendue), pas seulement le fond du thème.
for (let i = 0; i < 30; i++) {
  const r = await c.call("Runtime.evaluate", {
    expression: `!!document.querySelector('form, [class*="authBox"], input[name="email"]')`,
    returnByValue: true,
  });
  if (r.result?.result?.value) break;
  await sleep(2000);
}
await sleep(1500);
const png = await c.call("Page.captureScreenshot", { format: "png" });
if (png.result?.data) writeFileSync(shot, Buffer.from(png.result.data, "base64"));

const linux = process.env.SMOKE_LINUX === "1";

/**
 * Adresses que WebRTC propose : celle de Tailscale bloque les appels sur « DTLS ». Micro (virtuel)
 * ouvert, comme dans un appel : sans lui, Chromium masque les adresses et s'en tient à une interface.
 */
async function candidates() {
  const r = await c.call("Runtime.evaluate", {
    awaitPromise: true,
    returnByValue: true,
    expression: `(async () => {
      const mic = await navigator.mediaDevices.getUserMedia({ audio: true });
      const pc = new RTCPeerConnection();
      pc.createDataChannel("x");
      const found = [];
      pc.onicecandidate = (e) => e.candidate?.candidate && found.push(e.candidate.candidate.split(" ")[4]);
      await pc.setLocalDescription(await pc.createOffer());
      await new Promise((r) => setTimeout(r, 3000));
      pc.close();
      mic.getTracks().forEach((t) => t.stop());
      return [...new Set(found)];
    })()`,
  });
  const error = r.result?.exceptionDetails?.exception;
  return error ? [`error: ${error.description}`] : r.result?.result?.value ?? [];
}

/** Codecs réellement reçus par un (faux) serveur vocal quand la page annonce H264 et VP8. */
async function announcedCodecs() {
  const server = createServer();
  const received = new Promise((resolve) => {
    server.on("upgrade", (req, socket) => {
      const accept = createHash("sha1").update(req.headers["sec-websocket-key"] + "258EAFA5-E914-47DA-95CA-C5AB0DC85B11").digest("base64");
      socket.write(`HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: ${accept}\r\n\r\n`);
      socket.on("error", () => {});
      socket.once("data", (b) => {
        const long = (b[1] & 127) === 126;
        const length = long ? b.readUInt16BE(2) : b[1] & 127;
        const start = long ? 4 : 2;
        const mask = b.subarray(start, start + 4);
        const text = Buffer.from(b.subarray(start + 4, start + 4 + length)).map((v, i) => v ^ mask[i % 4]);
        resolve(JSON.parse(Buffer.from(text).toString()).d.codecs.map((x) => x.name));
        socket.destroy();
      });
    });
    setTimeout(() => resolve(null), 10000);
  });
  await new Promise((r) => server.listen(0, "127.0.0.1", r));
  await c.call("Runtime.evaluate", {
    expression: `(() => { const ws = new WebSocket("ws://127.0.0.1:${server.address().port}");
      ws.onopen = () => ws.send(JSON.stringify({ op: 1, d: { codecs: [{ name: "opus" }, { name: "H264" }, { name: "VP8" }] } })); })()`,
  });
  const codecs = await received;
  server.close();
  return codecs;
}

/** Frappe réelle au clavier français, touches mortes comprises (la page peut encore se redessiner : 5 essais). */
async function typedAccents() {
  const evaluate = async (expression) =>
    (await c.call("Runtime.evaluate", { expression, returnByValue: true })).result?.result?.value;
  const field = `document.querySelector('input[name="email"]')`;
  let typed = "";
  for (let i = 0; i < 5 && typed !== "êôëé"; i++) {
    if (i) await sleep(3000);
    if (!(await evaluate(`(() => { const e = ${field}; e?.focus(); e?.select(); return !!e; })()`))) continue;
    execFileSync("xdotool", ["key", "--delay", "90", "dead_circumflex", "e", "dead_circumflex", "o", "dead_diaeresis", "e", "eacute"]);
    await sleep(500);
    typed = await evaluate(`${field}?.value`);
  }
  return typed;
}

if (linux) {
  result.webrtcAddresses = await candidates();
  result.announcedCodecs = await announcedCodecs();
  result.typedAccents = await typedAccents();
}
c.close();

console.log(JSON.stringify(result, null, 2));
const failures = ["shelter", "vencord", "witnessPlugin"].filter((k) => !result[k]);
if (!result.glassTheme) failures.push("glassTheme");
if (result.RTCPeerConnection !== "function") failures.push("RTCPeerConnection");
if (linux) {
  if (!result.webrtcAddresses.length || result.webrtcAddresses.some((a) => !isIP(a) || a.startsWith("100.64.") || a.startsWith("fd7a:115c:a1e0:"))) failures.push("webrtcAddresses");
  if (result.announcedCodecs?.join() !== "opus,VP8") failures.push("announcedCodecs");
  if (result.typedAccents !== "êôëé") failures.push("typedAccents");
}
if (failures.length) {
  console.error(`✗ failed: ${failures.join(", ")}`);
  process.exit(1);
}
console.log("✓ Dionysos Glass runs: Discord, Shelter, embedded Vencord, glass theme, WebRTC");
process.exit(0);
