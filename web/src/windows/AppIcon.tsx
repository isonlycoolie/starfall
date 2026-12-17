import type { ReactNode } from "react";

export type AppName = "start" | "explorer" | "chrome" | "excel" | "word" | "outlook" | "settings";

/** The tile with a letter that Office apps share. */
const office = (letter: string, dark: string, page: ReactNode) => (
  <>
    {page}
    <rect x="1" y="7" width="13" height="13" rx="2" fill={dark} />
    <text x="7.5" y="17" textAnchor="middle" fontSize="9.5" fontWeight="700" fill="#fff" fontFamily="'Segoe UI', sans-serif">
      {letter}
    </text>
  </>
);

// Drawn simply, so that people know which program they are looking at.
const icons: Record<Exclude<AppName, "chrome">, ReactNode> = {
  start: (
    <g fill="#0a78d4">
      <rect x="3" y="3" width="8.5" height="8.5" rx="1" />
      <rect x="12.5" y="3" width="8.5" height="8.5" rx="1" />
      <rect x="3" y="12.5" width="8.5" height="8.5" rx="1" />
      <rect x="12.5" y="12.5" width="8.5" height="8.5" rx="1" />
    </g>
  ),
  explorer: (
    <>
      <path d="M2 6c0-1.1.9-2 2-2h4.6c.5 0 1 .2 1.4.6L11.4 6H20a2 2 0 0 1 2 2v3H2V6Z" fill="#d89b1c" />
      <rect x="2" y="8" width="20" height="12.5" rx="2" fill="#ffd257" />
      <path d="M6 20.5v-3c0-.8.7-1.5 1.5-1.5h9c.8 0 1.5.7 1.5 1.5v3H6Z" fill="#2b88d8" />
    </>
  ),
  excel: office("X", "#107c41", <><rect x="6" y="2" width="17" height="20" rx="2" fill="#21a366" /><path d="M14.5 2H21a2 2 0 0 1 2 2v3h-8.5V2Z" fill="#33c481" /><path d="M14.5 12H23v5h-8.5z" fill="#107c41" /><path d="M6 12h8.5v5H6z" fill="#185c37" /></>),
  word: office("W", "#185abd", <><rect x="6" y="2" width="17" height="20" rx="2" fill="#2b7cd3" /><path d="M8 2h13a2 2 0 0 1 2 2v3H6V4c0-1.100.9-2 2-2Z" fill="#41a5ee" /><path d="M6 12h17v5H6z" fill="#185abd" /><path d="M6 17h17v3a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2v-3Z" fill="#103f91" /></>),
  outlook: office("O", "#0f6cbd", <><path d="M7 3h14a1.500 1.500 0 0 1 1.500 1.500V12H5.500V4.500A1.500 1.500 0 0 1 7 3Z" fill="#28a8ea" /><path d="M5 11l9 5.500L23 11v8.500a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V11Z" fill="#1490df" /><path d="m23 11-18 10.300c.4.200 1.200.2 2 .2h14a2 2 0 0 0 2-2V11Z" fill="#50d9ff" opacity=".6" /></>),
  settings: (
    <>
      <path d="m10.200 2-.6 2.600-1.700.7-2.300-1.400-2.500 2.500 1.400 2.300-.7 1.700L1.500 11v3l2.300.6.700 1.700-1.400 2.300 2.500 2.500 2.300-1.400 1.700.7.600 2.100h3.600l.600-2.100 1.700-.7 2.300 1.400 2.500-2.500-1.400-2.300.7-1.700 2.300-.6v-3l-2.300-.6-.7-1.700 1.400-2.300-2.500-2.500-2.300 1.400-1.700-.7-.600-2.600h-3.600Z" fill="#6b7785" />
      <circle cx="12" cy="12.400" r="5.600" fill="#dfe5ec" />
      <circle cx="12" cy="12.400" r="3" fill="#1683d8" />
    </>
  ),
};

export function AppIcon({ name, size = 16 }: { name: AppName; size?: number }) {
  if (name === "chrome") return <img src="/apps/chrome.svg" alt="" width={size} height={size} />;
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" aria-hidden>
      {icons[name]}
    </svg>
  );
}
