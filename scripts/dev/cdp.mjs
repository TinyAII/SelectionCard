// Dev-only CDP helper: talk to our own Tauri WebView2 pages (started with
// WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=PORT).
// Usage:
//   node cdp.mjs <port> <title-or-url-substring> eval "<js expression>"
//   node cdp.mjs <port> <title-or-url-substring> shot <out.png>
import fs from "node:fs";

const [port, match, action, payload] = process.argv.slice(2);
if (!port || !match || !action) {
  console.error("usage: node cdp.mjs <port> <match> <eval|shot> <payload>");
  process.exit(2);
}

async function main() {
  const list = await (await fetch(`http://127.0.0.1:${port}/json`)).json();
  const page = list.find((t) => {
    if (t.type !== "page") return false;
    if (match.startsWith("id:")) return t.id === match.slice(3);
    if (match.startsWith("url:")) return t.url === match.slice(4);
    return t.title.includes(match) || t.url.includes(match);
  });
  if (!page) throw new Error("target not found: " + match);
  const ws = new WebSocket(page.webSocketDebuggerUrl);
  let nextId = 1;
  const pending = new Map();
  ws.addEventListener("message", (ev) => {
    const msg = JSON.parse(ev.data);
    if (msg.id && pending.has(msg.id)) {
      pending.get(msg.id)(msg);
      pending.delete(msg.id);
    }
  });
  await new Promise((resolve, reject) => {
    ws.addEventListener("open", resolve);
    ws.addEventListener("error", reject);
  });
  const send = (method, params = {}) =>
    new Promise((resolve) => {
      const id = nextId++;
      pending.set(id, resolve);
      ws.send(JSON.stringify({ id, method, params }));
    });

  if (action === "eval") {
    const res = await send("Runtime.evaluate", {
      expression: payload,
      awaitPromise: true,
      returnByValue: true,
      userGesture: true,
    });
    if (res.error) throw new Error(JSON.stringify(res.error));
    const r = res.result;
    if (r.exceptionDetails) {
      console.error("EXCEPTION", JSON.stringify(r.exceptionDetails.exception?.description || r.exceptionDetails));
      process.exitCode = 1;
    } else {
      const value = r.result?.value;
      console.log(typeof value === "string" ? value : JSON.stringify(value, null, 2));
    }
  } else if (action === "shot") {
    const res = await send("Page.captureScreenshot", { format: "png", captureBeyondViewport: false });
    if (!res.result?.data) throw new Error("no screenshot data: " + JSON.stringify(res));
    fs.writeFileSync(payload, Buffer.from(res.result.data, "base64"));
    console.log("saved", payload);
  } else {
    throw new Error("unknown action " + action);
  }
  ws.close();
}

main().catch((e) => {
  console.error(String(e?.stack || e));
  process.exit(1);
});
