// Smoke test de Dionysos Glass, appli installée et lancée avec un port de débogage (CDP).
//   node check.mjs <port> <capture.png>
// Attend la page Discord, vérifie Shelter, le Vencord embarqué, le plugin témoin, le thème glass
// et les API WebRTC, enregistre une capture (page de connexion : aucune donnée personnelle).
import { writeFileSync } from "node:fs";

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
c.close();

console.log(JSON.stringify(result, null, 2));
const failures = ["shelter", "vencord", "witnessPlugin"].filter((k) => !result[k]);
if (!result.glassTheme) failures.push("glassTheme");
if (result.RTCPeerConnection !== "function") failures.push("RTCPeerConnection");
if (failures.length) {
  console.error(`✗ failed: ${failures.join(", ")}`);
  process.exit(1);
}
console.log("✓ Dionysos Glass runs: Discord, Shelter, embedded Vencord, glass theme, WebRTC");
process.exit(0);
