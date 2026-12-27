import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

export const CATEGORIES = [
  "api_key", "password", "random_string", "email", "phone", "card", "iban",
  "ip_address", "hostname", "user_path", "custom",
] as const;
export type Category = (typeof CATEGORIES)[number];
export type Confidence = "low" | "medium" | "high";
export type Rect = { x: number; y: number; w: number; h: number };
export type Region = { category: Category; confidence: Confidence; rects: Rect[] };
export type Warning = "no_text" | "low_confidence" | "tiny_text";
export type Report = { engine: string; regions: Region[]; warnings: Warning[]; elapsed_ms: number };

export type Session = {
  id: number;
  source: "capture" | "clipboard" | "folder" | "import" | "sample";
  width: number;
  height: number;
} & ({ state: "scanning" } | { state: "ready"; report: Report } | { state: "failed"; reason: string });

export type Profile = {
  name: string;
  categories: Category[];
  phone_regions: string[];
  custom_patterns: { name: string; pattern: string }[];
  custom_terms?: string[];
};

export type Settings = {
  onboarded: boolean;
  locale: string;
  profile: Profile;
  mask: { color: [number, number, number]; labels: boolean };
  shortcut: string;
  watch_folders: boolean;
  folders: string[];
  watch_clipboard: boolean;
  auto_copy: boolean;
};

export type Snapshot = {
  settings: Settings;
  features: { os: string; private_capture: boolean; folder_watch: boolean; clipboard_watch: boolean };
  paused: boolean;
  capturing: boolean;
  autostart: boolean;
  ocr_ready: boolean;
  problems: { shortcut: boolean; folder: boolean; permission: boolean };
  sessions: Session[];
};

export type Mask = { rect: Rect; category: Category | null };
export type ExportResult =
  | { result: "done"; verified: boolean }
  | { result: "leftovers"; regions: Region[] }
  | { result: "unverified" }
  | { result: "cancelled" };

export const api = {
  state: () => invoke<Snapshot>("get_state"),
  importImage: (bytes: Uint8Array) => invoke<number>("import_image", bytes),
  sample: () => invoke<number>("load_sample"),
  paste: () => invoke<number>("paste_image"),
  choose: () => invoke<void>("choose_image"),
  capture: () => invoke<void>("start_capture"),
  frame: (id: number) => invoke<ArrayBuffer>("frame_png", { id }),
  close: (id: number) => invoke<void>("close_image", { id }),
  export: (req: { id: number; masks: Mask[]; kept: Rect[]; target: "clipboard" | "file"; confirmed: boolean }) =>
    invoke<ExportResult>("export_image", { req }),
  update: (settings: Settings) => invoke<void>("update_settings", { update: settings }),
  pause: (paused: boolean) => invoke<void>("set_paused", { paused }),
  autostart: (on: boolean) => invoke<void>("set_autostart", { on }),
  addFolder: () => invoke<void>("add_folder"),
  removeFolder: (path: string) => invoke<void>("remove_folder", { path }),
  exportProfile: () => invoke<boolean>("export_profile"),
  importProfile: () => invoke<boolean>("import_profile"),
  onChanged: (fn: () => void) => listen("changed", fn),
  onProblem: (fn: (message: string) => void) => listen<string>("problem", (e) => fn(e.payload)),
};
