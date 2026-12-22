#!/usr/bin/env node
// JSON spec -> one self-contained SVG in the IsoStack style. No dependencies.
// Usage: node iso_stack.mjs spec.json out.svg [--dark]
import { readFileSync, writeFileSync } from "node:fs";

const args = process.argv.slice(2);
const dark = args.includes("--dark");
const [specPath, outPath] = args.filter((a) => !a.startsWith("--"));
if (!specPath || !outPath) {
  console.error("Usage: node iso_stack.mjs spec.json out.svg [--dark]");
  process.exit(1);
}
const fail = (message) => {
  console.error(`Error: ${message}`);
  process.exit(1);
};

const C30 = Math.sqrt(3) / 2;
const W = 250, D = 170, H = 24;
const TONES = {
  grey: [200, 203, 208], paper: [244, 245, 247], orange: [253, 148, 88], green: [134, 218, 154],
  yellow: [249, 214, 104], blue: [125, 196, 245], purple: [190, 174, 250], pink: [240, 168, 216],
  teal: [86, 204, 190], coral: [255, 134, 124], lime: [190, 224, 110], white: [255, 255, 255],
};
const color = (c) => {
  if (TONES[c]) return TONES[c];
  if (/^#[0-9a-f]{6}$/i.test(c ?? "")) return [1, 3, 5].map((i) => parseInt(c.slice(i, i + 2), 16));
  return fail(`unknown color "${c}". Use #rrggbb or one of: ${Object.keys(TONES).join(", ")}`);
};
const lighten = (c) => c.map((v) => v + (255 - v) * 0.5);
const css = (c, k = 1) => `rgb(${c.map((v) => Math.round(v * k)).join(",")})`;
const esc = (s) => String(s).replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]);
const P = (x, y, z) => [(x - y) * C30, (x + y) / 2 - z];
const n = (v) => Number(v.toFixed(2));
const poly = (pts, fill, extra = "") =>
  `<polygon points="${pts.map((p) => P(...p).map(n).join(",")).join(" ")}" fill="${fill}" ${extra}/>`;

function box(x, y, z, w, d, h, rgb, dashed) {
  const t = z + h;
  return `<g stroke="rgb(15,23,42)" stroke-opacity=".25" stroke-width=".8" stroke-linejoin="round"${dashed ? ' stroke-dasharray="4 3"' : ""}>` +
    poly([[x, y + d, z], [x + w, y + d, z], [x + w, y + d, t], [x, y + d, t]], css(rgb, 0.78)) +
    poly([[x + w, y, z], [x + w, y + d, z], [x + w, y + d, t], [x + w, y, t]], css(rgb, 0.6)) +
    poly([[x, y, t], [x + w, y, t], [x + w, y + d, t], [x, y + d, t]], css(rgb)) + "</g>";
}
function faceText(plane, at, size, text, middle) {
  const [sx, sy] = P(...at);
  const m = plane === "top" ? [C30, 0.5, -C30, 0.5] : [C30, 0.5, 0, 1];
  return `<text transform="matrix(${m.map((v) => v.toFixed(4)).join(" ")} ${n(sx)} ${n(sy)})" font-size="${n(size)}" font-weight="${plane === "front" ? 700 : 600}" fill="#0f172a"${middle ? ' text-anchor="middle"' : ""}>${esc(text)}</text>`;
}

const spec = JSON.parse(readFileSync(specPath, "utf8"));
const layers = spec.layers;
if (!Array.isArray(layers) || layers.length < 2) fail("the spec needs a `layers` array, bottom to top, with at least two layers");
const last = layers.length - 1;
const pitch = spec.pitch ?? 80;
if (pitch < 72) fail("pitch must be at least 72, or each slab hides the tiles below it");
const index = (v, what) => (Number.isInteger(v) && v >= 0 && v <= last ? v : fail(`${what} must be a layer index from 0 (bottom) to ${last}`));

const ink = dark
  ? { strong: "#ffffff", text: "#c1c1c1", soft: "#a1a1a1", line: "#8b8b8b", shade: "rgba(0,0,0,.45)", bg: "#0b0f16" }
  : { strong: "#0f172a", text: "#414141", soft: "#737373", line: "#616161", shade: "rgba(15,23,42,.08)", bg: "#ffffff" };

// Rough text widths: good enough to size the canvas and place swatches.
const width = (text, size) => String(text).length * size * 0.6;
const x1 = P(W, 0, 0)[0] + 22;
const legendX = x1 + 10;
const rowWidth = (l) => Math.max(
  width(l.name, 14) + 18,
  width(l.what ?? "", 13),
  l.options ? l.options.reduce((s, o) => s + 22 + width(o.name, 12), 0) : width(l.detail ?? "", 13),
);
const x0 = P(0, D, 0)[0] - (spec.bracket ? 39 : 16);
const y0 = -(last * pitch + H + 14);
const y1 = (W + D) / 2 + 12;
const right = legendX + Math.max(...layers.map(rowWidth)) + 8;

let svg = poly([[-4, 8, 0], [W + 10, 8, 0], [W + 10, D + 14, 0], [-4, D + 14, 0]], ink.shade);
let legend = "";

layers.forEach((l, i) => {
  if (!l.name) fail(`layer ${i} has no name`);
  const rgb = color(l.color);
  const z = i * pitch;
  const sx = l.span?.x ?? 0;
  const sw = l.span?.w ?? W;
  svg += box(sx, 0, z, sw, D, H, rgb, l.idle) + faceText("front", [sx + 12, D, z + 7.5], 14, l.name);

  const tiles = l.options?.map((o) => ({ text: o.short ?? o.name, rgb: color(o.color) })) ??
    (l.parts ?? []).map((text) => ({ text, rgb: lighten(rgb) }));
  if (tiles.length > 5) fail(`"${l.name}" has ${tiles.length} tiles; five is the most that stays readable`);
  const tw = (sw - 16 - 6 * (tiles.length - 1)) / tiles.length;
  tiles.forEach((t, k) => {
    const x = sx + 8 + k * (tw + 6);
    const size = Math.min(10.5, (tw - 5) / (t.text.length * 0.6));
    if (size < 8) console.warn(`Warning: "${t.text}" only fits at ${size.toFixed(1)}px. Shorten it or use fewer tiles.`);
    svg += box(x, D - 40, z + H, tw, 32, 9, t.rgb) + faceText("top", [x + tw / 2, D - 20.5, z + H + 9], size, t.text, true);
  });

  const y = P(W, 0, z + H / 2)[1];
  const end = sx + sw;
  const lx = P(end, W - end, 0)[0];
  svg += `<path d="M${n(lx)},${n(y)} H${n(x1)}" stroke="${ink.line}"/><circle cx="${n(lx)}" cy="${n(y)}" r="2.4" fill="${ink.line}"/>`;

  const sub = (dy, text, fill) => `<text x="${n(legendX)}" y="${n(y + dy)}" font-size="13" fill="${fill}">${esc(text)}</text>`;
  legend += `<rect x="${n(legendX + 0.5)}" y="${n(y - 5)}" width="9" height="9" rx="2" fill="${css(rgb)}" stroke="${ink.line}"/>` +
    `<text x="${n(legendX + 18)}" y="${n(y + 5)}" font-size="14" font-weight="600" fill="${ink.strong}">${esc(l.name)}</text>` +
    (l.what ? sub(23, l.what, ink.text) : "");
  if (l.options) {
    let ox = legendX;
    for (const o of l.options) {
      legend += `<circle cx="${n(ox + 4)}" cy="${n(y + 36.5)}" r="3.8" fill="${css(color(o.color))}" stroke="${ink.line}"/>` +
        `<text x="${n(ox + 12)}" y="${n(y + 41)}" font-size="12" fill="${ink.text}">${esc(o.name)}</text>`;
      ox += 22 + width(o.name, 12);
    }
  } else if (l.detail) legend += sub(41, l.detail, ink.soft);
});

for (const f of spec.flows ?? []) {
  const from = index(f.from, "flow.from"), to = index(f.to, "flow.to");
  if (from <= to) fail("a flow runs downwards: `from` must be the upper layer. Use both: true for two-way.");
  const [x, a] = P(f.x ?? 8, D, from * pitch - 3);
  const [, b] = P(f.x ?? 8, D, to * pitch + H + 2);
  const shaft = `M${n(x)},${n(a + (f.both ? 7 : 0))} V${n(b - 7)}`;
  const heads = `M${n(x - 4.5)},${n(b - 8)} h9 L${n(x)},${n(b)} z` + (f.both ? ` M${n(x - 4.5)},${n(a + 8)} h9 L${n(x)},${n(a)} z` : "");
  svg += `<path d="${shaft} ${heads}" stroke="#fff" stroke-width="5" stroke-linejoin="round" fill="#fff"/>` +
    `<path d="${shaft}" stroke="#0f172a" stroke-width="2"/><path d="${heads}" fill="#0f172a"/>`;
}

if (spec.bracket) {
  const side = (i) => P(0, D, i * pitch + H / 2)[1];
  const a = side(index(spec.bracket.to, "bracket.to")), b = side(index(spec.bracket.from, "bracket.from"));
  const bx = x0 + 22;
  svg += `<path d="M${bx + 8},${n(a)} H${bx} V${n(b)} H${bx + 8}" fill="none" stroke="${ink.line}"/>` +
    `<text transform="translate(${bx - 8} ${n((a + b) / 2)}) rotate(-90)" text-anchor="middle" font-size="12.5" font-weight="600" fill="${ink.text}">${esc(spec.bracket.text)}</text>`;
}

const label = spec.label ?? `Stacked layers, top to bottom: ${[...layers].reverse().map((l) => l.name).join(", ")}`;
const vw = n(right - x0), vh = n(y1 - y0);
writeFileSync(outPath, `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${n(x0)} ${n(y0)} ${vw} ${vh}" width="${vw}" height="${vh}" role="img" aria-label="${esc(label)}" font-family="Inter, system-ui, sans-serif">` +
  `<rect x="${n(x0)}" y="${n(y0)}" width="${vw}" height="${vh}" fill="${spec.background ?? ink.bg}"/>${svg}${legend}</svg>\n`);
console.log(`Wrote ${outPath} (${layers.length} layers, ${Math.round(vw)}×${Math.round(vh)})`);
