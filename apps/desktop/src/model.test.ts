import { expect, test } from "vitest";
import type { Region } from "./api";
import * as m from "./model";

const region = (category: Region["category"], x: number): Region => ({
  category, confidence: "high", rects: [{ x, y: 0, w: 10, h: 10 }],
});

test("suggestions start covered", () => {
  const items = m.fromRegions([region("email", 0), region("phone", 50)]);
  expect(m.masks(items)).toHaveLength(2);
  expect(m.kept(items)).toHaveLength(0);
});

test("switching one off moves it from masks to kept", () => {
  let items = m.fromRegions([region("email", 0), region("phone", 50)]);
  items = m.toggle(items, items[0]!.id);
  expect(m.masks(items).map((x) => x.category)).toEqual(["phone"]);
  expect(m.kept(items)).toEqual([{ x: 0, y: 0, w: 10, h: 10 }]);
});

test("category switch leaves drawn boxes alone", () => {
  const [items] = m.draw(m.fromRegions([region("email", 0)]), { x: 5, y: 5, w: 5, h: 5 });
  expect(m.masks(m.setCategory(items, "email", false)).map((x) => x.category)).toEqual([null]);
});

test("undo and redo", () => {
  let h = m.start(m.fromRegions([region("email", 0)]));
  h = m.commit(h, m.toggle(h.now, h.now[0]!.id));
  expect(h.now[0]!.on).toBe(false);
  h = m.undo(h);
  expect(h.now[0]!.on).toBe(true);
  h = m.redo(h);
  expect(h.now[0]!.on).toBe(false);
  expect(m.redo(h)).toBe(h);
  h = m.commit(m.undo(h), m.draw(h.now, { x: 0, y: 0, w: 1, h: 1 })[0]);
  expect(h.future).toHaveLength(0);
});

test("new rules keep drawn boxes and earlier choices", () => {
  let items = m.fromRegions([region("email", 0), region("phone", 50)]);
  items = m.toggle(items, items[0]!.id);
  [items] = m.draw(items, { x: 1, y: 1, w: 9, h: 9 });
  items = m.withSuggestions(items, [region("email", 0), region("card", 80)]);
  expect(items.map((i) => [i.category, i.on])).toEqual([["email", false], ["card", true], [null, true]]);
});

test("drawing works in every direction and resizing can flip", () => {
  expect(m.between({ x: 9.2, y: 8 }, { x: 2.7, y: 3.1 })).toEqual({ x: 2, y: 3, w: 8, h: 5 });
  expect(m.resize({ x: 10, y: 10, w: 10, h: 10 }, "se", -15, 5)).toEqual({ x: 5, y: 10, w: 5, h: 15 });
});

test("removing hides suggestions but deletes drawn boxes", () => {
  const [items, id] = m.draw(m.fromRegions([region("email", 0)]), { x: 5, y: 5, w: 5, h: 5 });
  expect(m.remove(items, id)).toHaveLength(1);
  expect(m.remove(items, items[0]!.id)[0]!.on).toBe(false);
});

test("boxes stay inside the image", () => {
  expect(m.clamp({ x: -5, y: 95, w: 20, h: 20 }, 100, 100)).toEqual({ x: 0, y: 95, w: 20, h: 5 });
});
