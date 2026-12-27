// Original line icons on a 20px grid.
const paths = {
  capture: "M3 7V4.5A1.5 1.5 0 0 1 4.5 3H7M13 3h2.5A1.5 1.5 0 0 1 17 4.5V7M17 13v2.5a1.5 1.5 0 0 1-1.5 1.5H13M7 17H4.5A1.5 1.5 0 0 1 3 15.5V13M7 10h6M10 7v6",
  open: "M3 15V5a1 1 0 0 1 1-1h4l2 2h6a1 1 0 0 1 1 1v8a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1Z",
  paste: "M7 4H5.5A1.5 1.5 0 0 0 4 5.5v10A1.5 1.5 0 0 0 5.5 17h9a1.5 1.5 0 0 0 1.5-1.5v-10A1.5 1.5 0 0 0 14.5 4H13M7.5 2.8h5v2.7h-5z",
  settings: "M3 6h8M15 6h2M3 14h2M9 14h8M13 4v4M7 12v4",
  back: "M12 4 6 10l6 6",
  copy: "M7 7h9v9H7zM4 13V4h9",
  save: "M10 3v9M6 9l4 4 4-4M4 16.5h12",
  undo: "M7 4 3.5 7.5 7 11M4 7.5h7.5a4.5 4.5 0 0 1 0 9H8",
  redo: "M13 4l3.500 3.500L13 11M16 7.500H8.500a4.500 4.500 0 0 0 0 9H12",
  plus: "M10 4.500v11M4.500 10h11",
  minus: "M4.500 10h11",
  trash: "M4 6h12M8 6V4h4v2M5.500 6l.7 10h7.600l.7-10",
  eye: "M2.500 10S5 5 10 5s7.500 5 7.500 5-2.500 5-7.500 5-7.500-5-7.500-5ZM10 12a2 2 0 1 0 0-4 2 2 0 0 0 0 4Z",
  cover: "M3 7.500h14v5H3z",
  check: "M4 10.500l4 4 8-9",
  alert: "M10 3 2.500 16.500h15L10 3ZM10 8v4M10 14.300v.2",
  folder: "M3 15V5a1 1 0 0 1 1-1h4l2 2h6a1 1 0 0 1 1 1v8a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1Z",
  clipboard: "M7 4H5.500A1.500 1.500 0 0 0 4 5.500v10A1.500 1.500 0 0 0 5.500 17h9a1.500 1.500 0 0 0 1.500-1.500v-10A1.500 1.500 0 0 0 14.500 4H13M7.500 2.800h5v2.700h-5zM7 9.500h6M7 12.500h4",
  close: "M5 5l10 10M15 5 5 15",
  pause: "M7 4.500v11M13 4.500v11",
  play: "M6 4l10 6-10 6z",
  spark: "M10 3v4M10 13v4M3 10h4M13 10h4",
} as const;

export type IconName = keyof typeof paths;

export const Icon = ({ name, size = 18 }: { name: IconName; size?: number }) => (
  <svg width={size} height={size} viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth="1.6" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
    <path d={paths[name]} />
  </svg>
);

export const Logo = ({ size = 22 }: { size?: number }) => (
  <svg width={size} height={size} viewBox="0 0 44 44" fill="none" aria-hidden="true">
    <path d="M6 14V9a3 3 0 0 1 3-3h5M30 6h5a3 3 0 0 1 3 3v5M38 30v5a3 3 0 0 1-3 3h-5M14 38H9a3 3 0 0 1-3-3v-5" stroke="currentColor" strokeWidth="3.6" strokeLinecap="round" />
    <rect x="9" y="16.500" width="26" height="11" rx="2.500" fill="var(--teal)" />
  </svg>
);
