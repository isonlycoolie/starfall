import { Arrow, Fall, Star, Voice } from "./parts";

const box = { viewBox: "0 0 300 210", "aria-hidden": true, width: "100%" } as const;

/** On a call, with a second request spoken to the screen. */
export const Hands = () => (
  <svg {...box}>
    <defs>
      <linearGradient id="cup" x1="0" y1="0" x2="1" y2="1"><stop stopColor="#fffdf6" /><stop offset="1" stopColor="#ffd874" /></linearGradient>
      <linearGradient id="pad" x1="0" y1="0" x2="0" y2="1"><stop stopColor="#4a4a50" /><stop offset="1" stopColor="#1d1d20" /></linearGradient>
      <linearGradient id="band" x1="0" y1="0" x2="1" y2="0"><stop stopColor="#fff" /><stop offset="1" stopColor="#ffe29a" /></linearGradient>
    </defs>
    <ellipse cx="176" cy="203" rx="82" ry="7" fill="#d99a1b" opacity="0.24" />
    <path d="M108 138v-14a68 68 0 0 1 136 0v14" fill="none" stroke="#e0a42c" strokeWidth="17" strokeLinecap="round" opacity="0.45" transform="translate(0 4)" />
    <path d="M108 138v-14a68 68 0 0 1 136 0v14" fill="none" stroke="url(#band)" strokeWidth="14" strokeLinecap="round" />
    <path d="M244 176c0 16-12 20-26 20h-18" fill="none" stroke="#fff" strokeWidth="6" strokeLinecap="round" />
    <rect x="176" y="188" width="30" height="15" rx="7.500" fill="url(#pad)" />
    <rect x="106" y="126" width="22" height="58" rx="11" fill="url(#pad)" />
    <rect x="224" y="126" width="22" height="58" rx="11" fill="url(#pad)" />
    <rect x="88" y="122" width="28" height="66" rx="14" fill="url(#cup)" />
    <rect x="236" y="122" width="28" height="66" rx="14" fill="url(#cup)" />
    <path d="M44 22h92a22 22 0 0 1 22 22v4a22 22 0 0 1-22 22H76L58 84V70H44a22 22 0 0 1-22-22v-4a22 22 0 0 1 22-22Z" fill="#fff" />
    <Voice x={42} y={46} bars={[8, 18, 28, 14, 24, 10, 20]} />
    <Star x={124} y={46} size={26} />
  </svg>
);

const keys = [0, 1, 2].flatMap((row) => [0, 1, 2, 3, 4].map((column) => ({ row, column })));

/** Every key left alone but the one that listens. */
export const Keys = () => (
  <svg {...box}>
    <defs>
      <linearGradient id="key" x1="0" y1="0" x2="0" y2="1"><stop stopColor="#fffaf8" /><stop offset="1" stopColor="#ffe9e2" /></linearGradient>
      <linearGradient id="speak" x1="0" y1="0" x2="0" y2="1"><stop stopColor="#5d8dff" /><stop offset="1" stopColor="#1f5cff" /></linearGradient>
    </defs>
    <g transform="translate(22 48) scale(0.95) rotate(-9 130 70) skewX(-9)">
      {keys.map(({ row, column }) => {
        const speaks = row === 1 && column === 2;
        const x = column * 56 + row * 12;
        const y = row * 52 - (speaks ? 14 : 0);
        return (
          <g key={`${row}${column}`} transform={`translate(${x} ${y})`}>
            <rect y={speaks ? 18 : 7} width="48" height="44" rx="11" fill={speaks ? "#0f3fc4" : "#eb9e88"} opacity={speaks ? 1 : 0.8} />
            {speaks && <rect y="9" width="48" height="44" rx="11" fill="#0f3fc4" />}
            <rect width="48" height="44" rx="11" fill={speaks ? "url(#speak)" : "url(#key)"} />
            {!speaks && <rect x="12" y="12" width="9" height="4" rx="2" fill="#f0b6a5" />}
            {speaks && (
              <g fill="none" stroke="#fff" strokeWidth="2.400" strokeLinecap="round">
                <rect x="19.500" y="9" width="9" height="15" rx="4.500" fill="#fff" stroke="none" />
                <path d="M15 20a9 9 0 0 0 18 0M24 29v5" />
              </g>
            )}
          </g>
        );
      })}
    </g>
  </svg>
);

const Lines = ({ x, y, widths, on }: { x: number; y: number; widths: number[]; on: number }) => (
  <>
    {widths.map((w, i) => (
      <g key={i}>
        {i === on && <rect x={x} y={y + i * 25 - 5} width="112" height="22" rx="7" fill="#2f6bff" />}
        <rect x={x + 9} y={y + i * 25 + 3} width={w} height="6" rx="3" fill={i === on ? "#fff" : "#bcd3ee"} />
        {i === on && <path d={`m${x + 99} ${y + i * 25 + 2} 4 4-4 4`} fill="none" stroke="#fff" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" />}
      </g>
    ))}
  </>
);

/** The right line, in the right menu. */
export const Menus = () => (
  <svg {...box}>
    <defs><filter id="lift" x="-20%" y="-20%" width="140%" height="150%"><feDropShadow dx="0" dy="8" stdDeviation="9" floodColor="#1b5fa8" floodOpacity="0.2" /></filter></defs>
    <g filter="url(#lift)">
      <rect x="22" y="42" width="128" height="158" rx="16" fill="#fff" />
      <Lines x={30} y={58} widths={[52, 70, 40, 62, 48]} on={2} />
    </g>
    <g filter="url(#lift)">
      <rect x="156" y="84" width="128" height="112" rx="16" fill="#fff" />
      <Lines x={164} y={101} widths={[60, 44, 66]} on={1} />
    </g>
    <Fall id="down" d="M92 8C150 16 206 48 246 112" width={6} />
    <Star x={250} y={122} size={44} fill="#bcd6ff" />
    <Arrow x={250} y={122} size={1.25} />
  </svg>
);

/** The same day, week after week, already done. */
export const Weeks = () => (
  <svg {...box}>
    <defs><filter id="page" x="-20%" y="-20%" width="140%" height="150%"><feDropShadow dx="0" dy="8" stdDeviation="10" floodColor="#7a2fa0" floodOpacity="0.2" /></filter></defs>
    <rect x="64" y="26" width="186" height="160" rx="20" fill="#dfa5f2" transform="rotate(7 150 110)" />
    <rect x="58" y="26" width="186" height="160" rx="20" fill="#eac2f8" transform="rotate(3 150 110)" />
    <g filter="url(#page)">
      <rect x="50" y="28" width="192" height="164" rx="20" fill="#fff" />
      <path d="M50 48a20 20 0 0 1 20-20h152a20 20 0 0 1 20 20v12H50Z" fill="#c565e6" />
    </g>
    <rect x="88" y="16" width="9" height="26" rx="4.500" fill="#7d2ea6" />
    <rect x="195" y="16" width="9" height="26" rx="4.500" fill="#7d2ea6" />
    <rect x="172" y="68" width="30" height="116" rx="12" fill="#eaf1ff" />
    {[0, 1, 2, 3].flatMap((week) =>
      [0, 1, 2, 3, 4, 5].map((day) =>
        day === 4 ? (
          <Star key={`${week}${day}`} x={187} y={84 + week * 28} size={23} />
        ) : (
          <circle key={`${week}${day}`} cx={day < 4 ? 72 + day * 29 : 220} cy={84 + week * 28} r="6" fill="#f0dcf7" />
        ),
      ),
    )}
  </svg>
);
