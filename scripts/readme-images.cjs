// Regenerates the README images in docs/readme from the browser preview
// (simulated data). Needs Playwright with Chromium installed globally:
//   npm run readme-images
const { execFileSync } = require("node:child_process");
const fs = require("node:fs");
const http = require("node:http");
const os = require("node:os");
const path = require("node:path");
const { chromium } = require("playwright");

const repo = path.join(__dirname, "..");
const out = path.join(repo, "docs", "readme");
const site = fs.mkdtempSync(path.join(os.tmpdir(), "winclean-preview-"));

const COVER = {
  en: {
    line: "Clean Windows your way.<br>See every change before it happens.",
    left: "Nothing has been changed yet",
    right: "Every change, <b>explained first</b>",
    rows: [
      ["Advertising ID", "Allowed", "Blocked"],
      ["Optional diagnostic data", "Your choice", "Required only"],
      ["Recall snapshots", "Allowed", "Blocked"],
      ["Copilot app", "Installed", "Uninstalled"],
      ["Widgets", "Allowed", "Blocked"],
      ["AI in Paint", "Allowed", "Blocked"],
    ],
  },
  es: {
    line: "Limpia Windows a tu manera.<br>Ves cada cambio antes de aplicarlo.",
    left: "Todavía no se ha cambiado nada",
    right: "Cada cambio, <b>explicado antes</b>",
    rows: [
      ["ID de publicidad", "Permitido", "Bloqueado"],
      ["Diagnóstico opcional", "Tú eliges", "Solo obligatorios"],
      ["Capturas de Recall", "Permitido", "Bloqueado"],
      ["App Copilot", "Instalada", "Desinstalada"],
      ["Widgets", "Permitido", "Bloqueado"],
      ["IA en Paint", "Permitido", "Bloqueado"],
    ],
  },
};

function coverHtml(c) {
  const rows = c.rows
    .map(([n, a, b]) => `<li><i></i><span>${n}</span><em>${a} → <b>${b}</b></em></li>`)
    .join("");
  return `<!doctype html><meta charset="utf-8"><style>
  *{box-sizing:border-box;margin:0}body{width:1280px;height:420px;background:#050606;color:#f1f3f3;font:16px/1.4 "Segoe UI Variable Text","Segoe UI",Inter,sans-serif;overflow:hidden}
  svg.folds{position:absolute;inset:0}
  .win{position:absolute;inset:18px;border:1px solid #ffffff17;border-top-color:#ffffff52;border-radius:18px;background:#101213d9;overflow:hidden}
  .glow{position:absolute;left:-140px;top:-60px;width:760px;height:520px;background:radial-gradient(closest-side,#9fe3d62b,#9fe3d600)}
  .bar{position:absolute;inset:0 0 auto;height:46px;display:flex;align-items:center;gap:11px;padding:0 22px;font-size:15px;font-weight:600}
  .bar svg:first-child{width:25px}.ctl{margin-left:auto;display:flex;gap:30px}.ctl svg{width:15px}
  .main{position:absolute;left:48px;top:96px;display:flex;gap:34px;align-items:center}
  .main img{width:148px;height:148px;filter:drop-shadow(0 18px 30px #000a)}
  h1{font:700 98px/1 "Segoe UI Variable Display","Segoe UI",Inter,sans-serif;letter-spacing:-.045em}
  p{margin-top:16px;color:#b9c0c1;font-size:22px;line-height:1.38}
  ul{position:absolute;right:26px;top:70px;width:440px;padding:0;list-style:none;font-size:14.5px;-webkit-mask:linear-gradient(90deg,#0000,#000 34%),linear-gradient(#0000,#000 16%,#000 70%,#0000);-webkit-mask-composite:source-in;opacity:.8}
  li{display:flex;align-items:center;gap:12px;padding:10.5px 0;border-top:1px solid #ffffff14}
  li i{width:16px;height:16px;border-radius:4px;background:#9fe3d6}li em{margin-left:auto;font-style:normal;color:#a2a9ab}li b{color:#f1f3f3;font-weight:600}
  .foot{position:absolute;inset:auto 0 0;height:46px;padding:0 26px;display:flex;align-items:center;justify-content:space-between;border-top:1px solid #ffffff17;color:#a2a9ab;font-size:15px}.foot b{color:#f1f3f3;font-weight:600}
  </style>
  <svg class="folds" viewBox="0 0 1280 420" width="1280" height="420"><defs>
    <linearGradient id="a" x2="1" y2="1"><stop stop-color="#34383a"/><stop offset="1" stop-color="#050606"/></linearGradient>
    <linearGradient id="b" x1="1" x2="0" y2="1"><stop stop-color="#34383a"/><stop offset=".7" stop-color="#050606"/></linearGradient></defs>
    <path fill="url(#a)" stroke="#8b9396" d="M-20 400C260 330 380 150 700 100S960 40 1020-20H-20z"/>
    <path fill="url(#b)" stroke="#8b9396" d="M420 440C600 290 880 330 1050 210S1220 90 1300 80V440z"/></svg>
  <div class="win"><div class="glow"></div>
    <div class="bar"><svg viewBox="30 128 452 258" fill="#9fe3d6"><path opacity=".5" d="M124 386h94l85-258h-94zM294 386h94l85-258h-94z"/><path d="M39 128h94l85 258h-94zM209 128h94l85 258h-94z"/></svg>WinClean
      <span class="ctl"><svg viewBox="0 0 16 16" stroke="#f1f3f3" fill="none"><path d="M3 8h10"/></svg><svg viewBox="0 0 16 16" stroke="#f1f3f3" fill="none"><rect x="3.5" y="3.5" width="9" height="9" rx="1"/></svg><svg viewBox="0 0 16 16" stroke="#f1f3f3" fill="none"><path d="m3.5 3.5 9 9M12.5 3.5l-9 9"/></svg></span></div>
    <ul>${rows}</ul>
    <div class="main"><img src="data:image/png;base64,${fs.readFileSync(path.join(repo, "src-tauri/icons/icon.png"), "base64")}"><div><h1>WinClean</h1><p>${c.line}</p></div></div>
    <div class="foot"><span>${c.left}</span><span>${c.right}</span></div>
  </div>`;
}

async function main() {
  const vite = path.join(repo, "node_modules", "vite", "bin", "vite.js");
  execFileSync(process.execPath, [vite, "build", "--outDir", site, "--emptyOutDir"], {
    cwd: repo,
    env: { ...process.env, VITE_MOCK: "1" },
    stdio: "ignore",
  });

  const types = { ".html": "text/html", ".js": "text/javascript", ".css": "text/css" };
  const server = http.createServer((req, res) => {
    const name = new URL(req.url, "http://x").pathname;
    const file = path.join(site, name === "/" ? "index.html" : path.normalize(name));
    if (!file.startsWith(site) || !fs.existsSync(file)) return res.writeHead(404).end();
    res.writeHead(200, { "content-type": types[path.extname(file)] ?? "text/plain" });
    res.end(fs.readFileSync(file));
  });
  await new Promise((done) => server.listen(0, "127.0.0.1", done));
  const base = `http://127.0.0.1:${server.address().port}/`;

  const browser = await chromium.launch();
  // Chromium re-encodes each capture as WebP: about ten times smaller than PNG.
  const save = async (page, name) => {
    const png = (await page.screenshot()).toString("base64");
    const encoder = await browser.newPage();
    const webp = await encoder.evaluate(async (data) => {
      const image = new Image();
      image.src = `data:image/png;base64,${data}`;
      await image.decode();
      const canvas = document.createElement("canvas");
      canvas.width = image.width;
      canvas.height = image.height;
      canvas.getContext("2d").drawImage(image, 0, 0);
      return canvas.toDataURL("image/webp", 0.9).split(",")[1];
    }, png);
    fs.writeFileSync(path.join(out, `${name}.webp`), Buffer.from(webp, "base64"));
    await encoder.close();
  };

  const app = async (name, lang, scheme, act, height = 700) => {
    const context = await browser.newContext({
      viewport: { width: 1080, height },
      deviceScaleFactor: 2,
      colorScheme: scheme,
      locale: lang === "es" ? "es-ES" : "en-US",
    });
    const page = await context.newPage();
    await page.goto(base);
    await page.waitForSelector(".primary");
    await act(page);
    await page.mouse.move(5, 400);
    await save(page, name);
    await context.close();
  };

  const review = async (page) => {
    await page.click("[data-level=max]");
    await page.click("[data-key=review]");
  };
  const manual = async (page) => {
    await page.click("[data-go=ai]");
    await page.click("[data-switch=paint-ai]");
    await page.click("[data-go=privacy]");
    await page.click("[data-switch=advertising-id]");
    await page.click("[data-switch=activity-history]");
  };

  const history = async (page) => {
    await page.click("[data-key=review]");
    await page.click("[data-run=apply]");
    await page.click("[data-key=finish]");
    await page.click("[data-key=nav-history]");
  };

  const cleanup = async (page) => {
    await page.click("[data-key=nav-cleanup]");
    await page.waitForSelector(".amount");
  };
  const uninstall = async (page) => {
    await page.click("[data-key=nav-programs]");
    await page.click('[data-program="pc:Atlas Maps"]');
    await page.click("[data-run=uninstall]");
    await page.waitForSelector("[data-left]");
  };
  const gaming = async (page) => {
    await page.click("[data-key=nav-gaming]");
  };

  const jobs = [];
  for (const lang of ["en", "es"]) {
    jobs.push(
      (async () => {
        const context = await browser.newContext({
          viewport: { width: 1280, height: 420 },
          deviceScaleFactor: 2,
        });
        const page = await context.newPage();
        await page.setContent(coverHtml(COVER[lang]));
        await save(page, `cover-${lang}`);
        await context.close();
      })(),
      app(`home-dark-${lang}`, lang, "dark", async () => {}),
      app(`home-light-${lang}`, lang, "light", async () => {}),
      app(`review-${lang}`, lang, "dark", review, 860),
      app(`manual-${lang}`, lang, "dark", manual),
      app(`history-${lang}`, lang, "dark", history),
      app(`cleanup-${lang}`, lang, "dark", cleanup, 860),
      app(`uninstall-${lang}`, lang, "dark", uninstall, 1010),
      app(`gaming-${lang}`, lang, "dark", gaming, 860),
    );
  }
  await Promise.all(jobs);
  await browser.close();
  server.close();
  fs.rmSync(site, { recursive: true, force: true });
}

main();
