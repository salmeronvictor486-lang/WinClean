// Makes the icons of the app, its installer and the website from
// src-tauri/icons/icon.svg. Needs Playwright with Chromium installed globally:
//   npm run icons
const fs = require("node:fs");
const path = require("node:path");
const { chromium } = require("playwright");

const icons = path.join(__dirname, "..", "src-tauri", "icons");
const svg = fs.readFileSync(path.join(icons, "icon.svg"), "utf8");
// Up to 48 px the shadows and the thin edge only blur the W, so it goes larger and without them.
const small = svg
  .replace(/<rect id="edge"[^>]*>/, "")
  .replaceAll(' filter="url(#shade)"', "")
  .replace('<g id="w">', '<g id="w" transform="translate(256 257) scale(1.08 1.16) translate(-256 -257)">');

// Windows bitmap, upside down as the format asks: 24 bits, or 32 with transparency.
function rows(pixels, width, height, bytes) {
  const line = Math.ceil((width * bytes) / 4) * 4;
  const data = Buffer.alloc(line * height);
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      const from = (y * width + x) * 4;
      const to = (height - 1 - y) * line + x * bytes;
      data[to] = pixels[from + 2];
      data[to + 1] = pixels[from + 1];
      data[to + 2] = pixels[from];
      if (bytes === 4) data[to + 3] = pixels[from + 3];
    }
  }
  return data;
}
function header(width, height, bits, size) {
  const head = Buffer.alloc(40);
  head.writeUInt32LE(40, 0);
  head.writeInt32LE(width, 4);
  head.writeInt32LE(height, 8);
  head.writeUInt16LE(1, 12);
  head.writeUInt16LE(bits, 14);
  head.writeUInt32LE(size, 20);
  return head;
}
function bmp({ pixels, width, height }) {
  const data = rows(pixels, width, height, 3);
  const file = Buffer.alloc(14);
  file.write("BM");
  file.writeUInt32LE(54 + data.length, 2);
  file.writeUInt32LE(54, 10);
  return Buffer.concat([file, header(width, height, 24, data.length), data]);
}
function ico(images) {
  const files = images.map(({ png, pixels, width }) => {
    if (width >= 256) return png;
    const data = rows(pixels, width, width, 4);
    const mask = Buffer.alloc(Math.ceil(width / 32) * 4 * width);
    return Buffer.concat([header(width, width * 2, 32, data.length + mask.length), data, mask]);
  });
  const head = Buffer.alloc(6 + 16 * files.length);
  head.writeUInt16LE(1, 2);
  head.writeUInt16LE(files.length, 4);
  let offset = head.length;
  files.forEach((file, i) => {
    const at = 6 + 16 * i;
    head[at] = head[at + 1] = images[i].width % 256;
    head.writeUInt16LE(1, at + 4);
    head.writeUInt16LE(32, at + 6);
    head.writeUInt32LE(file.length, at + 8);
    head.writeUInt32LE(offset, at + 12);
    offset += file.length;
  });
  return Buffer.concat([head, ...files]);
}

async function main() {
  const browser = await chromium.launch();
  const page = await browser.newPage();
  const draw = async (source, width, height = width) => {
    const result = await page.evaluate(
      async ([text, width, height]) => {
        const image = new Image();
        image.src = `data:image/svg+xml,${encodeURIComponent(text)}`;
        await image.decode();
        const canvas = document.createElement("canvas");
        canvas.width = width;
        canvas.height = height;
        const context = canvas.getContext("2d");
        context.drawImage(image, 0, 0, width, height);
        const { data } = context.getImageData(0, 0, width, height);
        return { png: canvas.toDataURL().split(",")[1], pixels: [...data] };
      },
      [source, width, height],
    );
    return { png: Buffer.from(result.png, "base64"), pixels: result.pixels, width, height };
  };
  const sized = (size) => draw((size <= 48 ? small : svg).replace("<svg ", `<svg width="${size}" height="${size}" `), size);
  const write = (name, data) => fs.writeFileSync(path.join(icons, name), data);

  write("32x32.png", (await sized(32)).png);
  write("128x128.png", (await sized(128)).png);
  write("128x128@2x.png", (await sized(256)).png);
  write("icon.png", (await sized(512)).png);
  const all = [];
  for (const size of [32, 16, 20, 24, 40, 48, 64, 128, 256]) all.push(await sized(size));
  write("icon.ico", ico(all));

  // Pictures of the installer: the first and last page, and the corner of the others.
  const inside = svg.replace(/^<svg[^>]*>|<\/svg>\s*$/g, "");
  const side = `<svg xmlns="http://www.w3.org/2000/svg" width="164" height="314" viewBox="0 0 164 314">
    <defs><linearGradient id="a" x2="1" y2="1"><stop stop-color="#34393b"/><stop offset=".85" stop-color="#08090a"/></linearGradient>
    <linearGradient id="b" x1="1" x2="0" y2="1"><stop stop-color="#2a2f31"/><stop offset=".7" stop-color="#08090a"/></linearGradient></defs>
    <rect width="164" height="314" fill="#08090a"/>
    <path fill="url(#a)" stroke="#8b9396" stroke-opacity=".6" d="M-5 150C40 138 62 100 104 82S150 44 170 34V-5H-5z"/>
    <path fill="url(#b)" stroke="#8b9396" stroke-opacity=".4" d="M20 320C64 250 108 274 136 220S156 176 170 168V320z"/>
    <svg x="37" y="96" width="90" height="90" viewBox="0 0 512 512">${inside}</svg></svg>`;
  const top = `<svg xmlns="http://www.w3.org/2000/svg" width="150" height="57" viewBox="0 0 150 57">
    <rect width="150" height="57" fill="#fff"/><svg x="98" y="7" width="43" height="43" viewBox="0 0 512 512">${inside}</svg></svg>`;
  write("installer-side.bmp", bmp(await draw(side, 164, 314)));
  write("installer-top.bmp", bmp(await draw(top, 150, 57)));
  await browser.close();
}

main();
