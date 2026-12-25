// Builds the website into dist-site/: site/ in both languages, the video and the
// real interface with simulated data as a demo.
//   npm run site
// The repository is not written in the code: GitHub gives it when publishing.
import { execFileSync } from "node:child_process";
import { cpSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const repo = path.join(path.dirname(fileURLToPath(import.meta.url)), "..");
const out = path.join(repo, "dist-site");
const name = process.env.GITHUB_REPOSITORY ?? "owner/WinClean";
if (!/^[\w.-]+\/[\w.-]+$/.test(name)) throw new Error(`Unexpected repository: ${name}`);
const [owner, project] = name.split("/");

rmSync(out, { recursive: true, force: true });
cpSync(path.join(repo, "site"), out, { recursive: true });

const vite = path.join(repo, "node_modules", "vite", "bin", "vite.js");
execFileSync(
  process.execPath,
  [vite, "build", "--base", "./", "--outDir", path.join(out, "demo"), "--emptyOutDir"],
  { cwd: repo, env: { ...process.env, VITE_MOCK: "1" }, stdio: "inherit" },
);

const demo = path.join(out, "demo", "index.html");
writeFileSync(
  demo,
  readFileSync(demo, "utf8").replace(
    "<head>",
    `<head><meta http-equiv="Content-Security-Policy" content="default-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; connect-src 'none'; base-uri 'none'">`,
  ),
);

for (const lang of ["es", "en"]) {
  cpSync(path.join(repo, `docs/video/winclean-${lang}.mp4`), path.join(out, `winclean-${lang}.mp4`));
}
cpSync(path.join(repo, "src-tauri/icons/128x128@2x.png"), path.join(out, "icon.png"));

const read = (file) => readFileSync(path.join(repo, file), "utf8");
const settings = JSON.parse(read("src/mock-settings.json"));
const { version } = JSON.parse(read("package.json"));
const LEVELS = { basic: 0, medium: 1, max: 2, gaming: 9 };
const inLevel = (n) => settings.filter((s) => (n === 9 ? LEVELS[s.level] === 9 : LEVELS[s.level] <= n)).length;
const escape = (text) => text.replace(/[&<>"]/g, (c) => `&#${c.charCodeAt(0)};`);
const RISK = { low: ["Riesgo bajo", "Low risk"], medium: ["Riesgo medio", "Medium risk"], high: ["Riesgo alto", "High risk"] };
const UNDO = {
  full: ["Se deshace del todo", "Full undo"],
  reinstall: ["Se reinstala, sin sus datos", "Reinstall, data is lost"],
  "data-loss": ["Borra datos para siempre", "Deletes data for good"],
};

// GitHub gives the address in SITE_URL, which matters when the account has its own domain.
const address = process.env.SITE_URL || `https://${owner.toLowerCase()}.github.io/${project}`;
const site = `${address.replace(/^http:/, "https:").replace(/\/+$/, "")}/`;
if (!/^https:\/\/[\w.-]+(\/[\w.-]+)*\/$/.test(site)) throw new Error(`Unexpected address: ${site}`);
const template = read("site/index.html");
for (const [i, lang] of ["es", "en"].entries()) {
  const rows = settings
    .map(
      (s) => `<details data-l="${LEVELS[s.level]}"><summary>${escape(s.name[lang])}</summary><div><p>${escape(s.about[lang])}</p>
<p>${["Pierdes:", "You lose:"][i]} ${escape(s.loses[lang])}</p>
<p class="row"><span class="${s.risk}">${RISK[s.risk][i]}</span> · <span>${UNDO[s.undo][i]}</span> · <a href="${escape(s.source)}">${["Fuente de Microsoft", "Microsoft source"][i]}</a></p></div></details>`,
    )
    .join("\n");
  const values = {
    REPO: name,
    NAME: project,
    SITE: site,
    PAGE: lang === "es" ? `${site}es/` : site,
    BASE: lang === "es" ? "../" : "",
    COUNT: settings.length,
    VERSION: version,
    SETTINGS: rows,
    L0: inLevel(0),
    L1: inLevel(1),
    L2: inLevel(2),
    L9: inLevel(9),
  };
  // [[español||English]] picks a language; __NAME__ is filled in here.
  const html = template
    .replace(/\[\[([^]*?)\|\|([^]*?)\]\]/g, (_, es, en) => (lang === "es" ? es : en))
    .replace(/__([A-Z0-9]+)__/g, (_, key) => {
      if (!(key in values)) throw new Error(`Unknown value ${key}`);
      return String(values[key]);
    });
  const folder = lang === "es" ? path.join(out, "es") : out;
  mkdirSync(folder, { recursive: true });
  writeFileSync(path.join(folder, "index.html"), html);
}
console.log(`Website ready in ${path.relative(repo, out)} for ${name}`);
