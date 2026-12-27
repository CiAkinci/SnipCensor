// Pure editor state: what is covered, and undo/redo. No DOM, no I/O.
import type { Category, Confidence, Mask, Rect, Region } from "./api";

export type Item = {
  id: string;
  /** null for a box the user drew. */
  category: Category | null;
  confidence: Confidence | null;
  boxes: Rect[];
  on: boolean;
};

export type History = { past: Item[][]; now: Item[]; future: Item[][] };

const LIMIT = 100;
let counter = 0;

const key = (r: Region) => `${r.category}:${r.rects.map((b) => `${b.x},${b.y}`).join(";")}`;

export function fromRegions(regions: Region[]): Item[] {
  return regions.map((r) => ({ id: key(r), category: r.category, confidence: r.confidence, boxes: r.rects, on: true }));
}

export const start = (items: Item[]): History => ({ past: [], now: items, future: [] });

export function commit(h: History, now: Item[]): History {
  return now === h.now ? h : { past: [...h.past, h.now].slice(-LIMIT), now, future: [] };
}

export function undo(h: History): History {
  const prev = h.past.at(-1);
  return prev ? { past: h.past.slice(0, -1), now: prev, future: [h.now, ...h.future] } : h;
}

export function redo(h: History): History {
  const [next, ...rest] = h.future;
  return next ? { past: [...h.past, h.now], now: next, future: rest } : h;
}

/** New rules, same image: replace suggestions, keep drawn boxes and choices. */
export function withSuggestions(items: Item[], regions: Region[]): Item[] {
  const off = new Set(items.filter((i) => !i.on).map((i) => i.id));
  const fresh = fromRegions(regions).map((i) => (off.has(i.id) ? { ...i, on: false } : i));
  return [...fresh, ...items.filter((i) => i.category === null)];
}

export const toggle = (items: Item[], id: string) => items.map((i) => (i.id === id ? { ...i, on: !i.on } : i));

export const setCategory = (items: Item[], c: Category | null, on: boolean) =>
  items.map((i) => (i.category === c ? { ...i, on } : i));

export function clamp(r: Rect, w: number, h: number): Rect {
  const x = Math.min(Math.max(0, r.x), w - 1);
  const y = Math.min(Math.max(0, r.y), h - 1);
  return { x, y, w: Math.min(r.w, w - x), h: Math.min(r.h, h - y) };
}

/** Rectangle between two points in any direction, on whole pixels. */
export function between(a: { x: number; y: number }, b: { x: number; y: number }): Rect {
  const x = Math.floor(Math.min(a.x, b.x));
  const y = Math.floor(Math.min(a.y, b.y));
  return { x, y, w: Math.ceil(Math.max(a.x, b.x)) - x, h: Math.ceil(Math.max(a.y, b.y)) - y };
}

export function draw(items: Item[], box: Rect): [Item[], string] {
  const id = `drawn-${++counter}`;
  return [[...items, { id, category: null, confidence: null, boxes: [box], on: true }], id];
}

export const setBox = (items: Item[], id: string, index: number, box: Rect) =>
  items.map((i) => (i.id === id ? { ...i, boxes: i.boxes.map((b, n) => (n === index ? box : b)) } : i));

/** Drawn boxes disappear; suggestions are switched off so they stay listed. */
export function remove(items: Item[], id: string): Item[] {
  const item = items.find((i) => i.id === id);
  if (!item) return items;
  return item.category === null ? items.filter((i) => i.id !== id) : items.map((i) => (i.id === id ? { ...i, on: false } : i));
}

export type Corner = "nw" | "ne" | "sw" | "se";

export function resize(box: Rect, corner: Corner, dx: number, dy: number): Rect {
  const l = box.x + (corner.endsWith("w") ? dx : 0);
  const r = box.x + box.w + (corner.endsWith("e") ? dx : 0);
  const t = box.y + (corner.startsWith("n") ? dy : 0);
  const b = box.y + box.h + (corner.startsWith("s") ? dy : 0);
  return between({ x: l, y: t }, { x: r, y: b });
}

export const masks = (items: Item[]): Mask[] =>
  items.filter((i) => i.on).flatMap((i) => i.boxes.map((rect) => ({ rect, category: i.category })));

export const kept = (items: Item[]): Rect[] => items.filter((i) => !i.on).flatMap((i) => i.boxes);
