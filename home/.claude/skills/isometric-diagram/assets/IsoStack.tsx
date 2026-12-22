import type { ReactNode } from "react";
import "./iso-stack.css";

/* An exploded isometric stack: thick labelled slabs, one description beside each.
   True isometric (30° axes). World axes: +x runs down-right, +y down-left, +z up, and one
   world unit is one SVG unit. Slabs are listed bottom to top. */

const C30 = Math.sqrt(3) / 2;
export const SLAB = { w: 250, d: 170, h: 24 };

export type RGB = [number, number, number];
type Pt = [number, number, number];

/* Mid-light tones: dark text stays readable on the top and the front face, in light and dark mode. */
export const TONES = {
  grey: [200, 203, 208],
  paper: [244, 245, 247],
  orange: [253, 148, 88],
  green: [134, 218, 154],
  yellow: [249, 214, 104],
  blue: [125, 196, 245],
  purple: [190, 174, 250],
  pink: [240, 168, 216],
} satisfies Record<string, RGB>;

export const project = (x: number, y: number, z = 0): [number, number] => [(x - y) * C30, (x + y) / 2 - z];
const points = (...p: Pt[]) =>
  p.map((q) => project(...q).map((n) => n.toFixed(2)).join(",")).join(" ");
const css = (c: RGB, k = 1) => `rgb(${c.map((v) => Math.round(v * k)).join(" ")})`;
const lighten = (c: RGB): RGB => c.map((v) => Math.round(v + (255 - v) * 0.5)) as RGB;

type Rect = { x: number; y: number; z?: number; w: number; d: number };

/** A flat rectangle in the plane z. Colour it with a Tailwind `fill-*` class. */
export const Tile = ({ x, y, z = 0, w, d, className }: Rect & { className: string }) => (
  <polygon points={points([x, y, z], [x + w, y, z], [x + w, y + d, z], [x, y + d, z])} className={className} />
);

/** A box lit from the top left: top face full colour, front face 78%, side face 60%. */
export const Box = ({ x, y, z = 0, w, d, h, rgb, dashed }: Rect & { h: number; rgb: RGB; dashed?: boolean }) => {
  const t = z + h;
  return (
    <g className="iso-box" strokeDasharray={dashed ? "4 3" : undefined}>
      <polygon points={points([x, y + d, z], [x + w, y + d, z], [x + w, y + d, t], [x, y + d, t])} style={{ fill: css(rgb, 0.78) }} />
      <polygon points={points([x + w, y, z], [x + w, y + d, z], [x + w, y + d, t], [x + w, y, t])} style={{ fill: css(rgb, 0.6) }} />
      <polygon points={points([x, y, t], [x + w, y, t], [x + w, y + d, t], [x, y + d, t])} style={{ fill: css(rgb) }} />
    </g>
  );
};

/** Text laid onto a top face ("top") or a front face ("front"), reading along +x. */
const FaceText = ({ plane, at, size, middle, children }: { plane: "top" | "front"; at: Pt; size: number; middle?: boolean; children: ReactNode }) => {
  const [sx, sy] = project(...at);
  const m = plane === "top" ? [C30, 0.5, -C30, 0.5] : [C30, 0.5, 0, 1];
  return (
    <text
      transform={`matrix(${m.map((n) => n.toFixed(4)).join(" ")} ${sx.toFixed(2)} ${sy.toFixed(2)})`}
      textAnchor={middle ? "middle" : "start"}
      fontSize={size}
      fontWeight={plane === "front" ? 700 : 600}
      className="iso-ink"
    >
      {children}
    </text>
  );
};

/** One of the things a layer can be: its tile on the slab and its swatch beside the name match. */
export type Option = {
  name: string;
  /** Shorter name for the tile. */
  short?: string;
  rgb: RGB;
  /** A square mark in a 0..1 box, drawn on the tile and used as the swatch. */
  logo?: ReactNode;
};

export type Layer = {
  name: string;
  rgb: RGB;
  /** One short line: what this layer does. */
  what: string;
  /** Names, numbers or ids, in a quieter colour. */
  detail?: string;
  /** Labels for the modules on the visible front strip. Five at most, about eight characters each. */
  parts?: string[];
  /** Instead of `parts`, the choices for this layer. Their names replace `detail`. Four at most. */
  options?: Option[];
  /** Custom drawing on the top face instead of `parts`; z is the height of that face. */
  draw?: (z: number) => ReactNode;
  /** Present but unused: dashed outline. */
  idle?: boolean;
  /** Cover only part of the width, so two layers can be parallel paths. */
  span?: { x: number; w: number };
};

/** A vertical arrow along the front edge, between layer indexes (0 is the bottom). */
export type Flow = { x: number; from: number; to: number; both?: boolean };

const extent = (l: Layer) => l.span ?? { x: 0, w: SLAB.w };

const LOGO = 22;

function Parts({ layer, z }: { layer: Layer; z: number }) {
  const tiles: Option[] =
    layer.options ?? (layer.parts ?? []).map((name) => ({ name, rgb: lighten(layer.rgb) }));
  const { x: x0, w: width } = extent(layer);
  const gap = 6;
  const w = (width - 16 - gap * (tiles.length - 1)) / tiles.length;
  const top = z + 9;
  return (
    <>
      {tiles.map(({ name, short = name, rgb, logo }, i) => {
        const x = x0 + 8 + i * (w + gap);
        // Shrink long names to fit; 0.6em is a safe average letter width.
        const size = Math.min(10.5, (w - 5) / (short.length * 0.6));
        const [lx, ly] = project(x + 10, SLAB.d - 35, top);
        return (
          <g key={name}>
            <Box x={x} y={SLAB.d - 40} z={z} w={w} d={32} h={9} rgb={rgb} />
            {logo && (
              <g transform={`matrix(${C30 * LOGO} ${LOGO / 2} ${-C30 * LOGO} ${LOGO / 2} ${lx} ${ly})`}>{logo}</g>
            )}
            <FaceText
              plane="top"
              at={[logo ? x + 10 + LOGO + 10 : x + w / 2, SLAB.d - 20.5, top]}
              middle={!logo}
              size={logo ? 12 : size}
            >
              {short}
            </FaceText>
          </g>
        );
      })}
    </>
  );
}

function FlowArrow({ flow, pitch }: { flow: Flow; pitch: number }) {
  const [x, y1] = project(flow.x, SLAB.d, flow.from * pitch - 3);
  const [, y2] = project(flow.x, SLAB.d, flow.to * pitch + SLAB.h + 2);
  const line = `M${x},${y1 + (flow.both ? 7 : 0)} V${y2 - 7}`;
  const heads = `M${x - 4.5},${y2 - 8} h9 L${x},${y2} z` + (flow.both ? ` M${x - 4.5},${y1 + 8} h9 L${x},${y1} z` : "");
  // The light casing keeps the arrow visible over coloured slabs and on a dark page.
  return (
    <g className="iso-flow">
      <path d={`${line} ${heads}`} className="iso-casing" />
      <path d={line} className="iso-shaft" />
      <path d={heads} className="iso-head" />
    </g>
  );
}

export default function IsoStack({
  layers,
  label,
  bracket,
  flows = [],
  pitch = 80,
}: {
  /** Bottom to top. */
  layers: Layer[];
  /** What the drawing shows, for screen readers. */
  label: string;
  /** Groups layers from..to (indexes) on the left. */
  bracket?: { from: number; to: number; text: string };
  flows?: Flow[];
  /** Distance between layers. At least 72, or the slab above hides the parts. */
  pitch?: number;
}) {
  const { w, d, h } = SLAB;
  const [leftEdge] = project(0, d);
  const x0 = leftEdge - (bracket ? 39 : 16);
  const x1 = project(w, 0)[0] + 22;
  const y0 = -((layers.length - 1) * pitch + h + 14);
  const y1 = (w + d) / 2 + 12;
  const labelY = (i: number) => project(w, 0, i * pitch + h / 2)[1];
  // A narrower slab's leader starts further along its side face, where that face meets the label's height.
  const leader = (i: number) => {
    const end = extent(layers[i]).x + extent(layers[i]).w;
    return project(end, w - end, i * pitch + h / 2);
  };
  const side = (i: number) => project(0, d, i * pitch + h / 2)[1];
  const bx = x0 + 22;

  return (
    <div className="iso-stack">
      <svg viewBox={`${x0} ${y0} ${x1 - x0} ${y1 - y0}`} role="img" aria-label={label}>
        <Tile x={-4} y={8} w={w + 14} d={d + 6} className="iso-shadow" />
        {layers.map((layer, i) => {
          const z = i * pitch;
          const s = extent(layer);
          return (
            <g key={i}>
              <Box x={s.x} y={0} z={z} w={s.w} d={d} h={h} rgb={layer.rgb} dashed={layer.idle} />
              <FaceText plane="front" at={[s.x + 12, d, z + 7.5]} size={14}>
                {layer.name}
              </FaceText>
              {layer.draw ? layer.draw(z + h) : <Parts layer={layer} z={z + h} />}
              {/* Inside the layer's group, so slabs above can cover it */}
              <g className="iso-leader">
                <line x1={leader(i)[0]} y1={labelY(i)} x2={x1} y2={labelY(i)} />
                <circle cx={leader(i)[0]} cy={labelY(i)} r={2.4} />
              </g>
            </g>
          );
        })}
        {flows.map((f, i) => (
          <FlowArrow key={i} flow={f} pitch={pitch} />
        ))}
        {bracket && (
          <>
            <path d={`M${bx + 8},${side(bracket.to)} H${bx} V${side(bracket.from)} H${bx + 8}`} className="iso-bracket" />
            <text
              transform={`translate(${bx - 8} ${(side(bracket.from) + side(bracket.to)) / 2}) rotate(-90)`}
              textAnchor="middle"
              className="iso-bracket-text"
            >
              {bracket.text}
            </text>
          </>
        )}
      </svg>
      <ol>
        {layers
          .map((layer, i) => (
            <li key={i} style={{ top: `${((labelY(i) - y0) / (y1 - y0)) * 100}%` }}>
              <b>
                <i style={{ background: css(layer.rgb) }} />
                {layer.name}
              </b>
              <span>{layer.what}</span>
              {layer.options ? (
                <span className="iso-options">
                  {layer.options.map(({ name, rgb, logo }) => (
                    <span key={name}>
                      {logo ? (
                        <svg viewBox="0 0 1 1" aria-hidden="true">
                          {logo}
                        </svg>
                      ) : (
                        <i style={{ background: css(rgb) }} />
                      )}
                      {name}
                    </span>
                  ))}
                </span>
              ) : (
                layer.detail && <span className="iso-detail">{layer.detail}</span>
              )}
            </li>
          ))
          .reverse()}
      </ol>
    </div>
  );
}
