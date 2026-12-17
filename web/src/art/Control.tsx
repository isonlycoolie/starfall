import { Fall, Logo, Star, Voice } from "./parts";

const box = { viewBox: "0 0 300 180", "aria-hidden": true, width: "100%" } as const;

const Soft = ({ id }: { id: string }) => (
  <filter id={id} x="-20%" y="-20%" width="140%" height="160%"><feDropShadow dx="0" dy="7" stdDeviation="9" floodColor="#274a9b" floodOpacity="0.16" /></filter>
);
const letters = { fontFamily: "var(--font-inter), sans-serif", fontWeight: 500, letterSpacing: "-0.02em" };

/** The question it stops for. */
export const Ask = () => (
  <svg {...box}>
    <defs><Soft id="ask" /></defs>
    <g transform="rotate(-8 92 70)">
      <rect x="40" y="26" width="112" height="78" rx="14" fill="#2f6bff" />
      <path d="m44 34 44 36c5 4 11 4 16 0l44-36" fill="none" stroke="#9dbcff" strokeWidth="5" strokeLinecap="round" strokeLinejoin="round" />
    </g>
    <g filter="url(#ask)">
      <rect x="76" y="66" width="188" height="92" rx="22" fill="#fff" />
      <Logo x={102} y={92} size={26} />
      <text x="124" y="97.500" fontSize="15.500" fill="#0d0d0d" {...letters}>Shall I send it?</text>
      <rect x="92" y="116" width="72" height="28" rx="14" fill="#f0f2f5" />
      <rect x="172" y="116" width="76" height="28" rx="14" fill="#0d0d0d" />
      <text x="128" y="134.500" fontSize="12.500" textAnchor="middle" fill="#3d3d3d" {...letters}>Not yet</text>
      <text x="210" y="134.500" fontSize="12.500" textAnchor="middle" fill="#fff" {...letters}>Yes</text>
    </g>
  </svg>
);

/** Your mouse, and starfall waiting beside it. */
export const Mouse = () => (
  <svg {...box}>
    <defs>
      <Soft id="mouse" />
      <linearGradient id="shell" x1="0" y1="0" x2="1" y2="1"><stop stopColor="#fff" /><stop offset="1" stopColor="#dde7fb" /></linearGradient>
    </defs>
    <path d="M112 -6c0 20 2 24-3 36" fill="none" stroke="#b9cdf6" strokeWidth="6" strokeLinecap="round" />
    <g filter="url(#mouse)" transform="rotate(-6 108 94)">
      <rect x="66" y="30" width="84" height="130" rx="42" fill="url(#shell)" />
      <path d="M108 30a42 42 0 0 1 42 42v10h-42Z" fill="#2f6bff" />
      <path d="M66 82h84M108 30v52" stroke="#c9d7f3" strokeWidth="2" />
      <rect x="102.500" y="46" width="11" height="24" rx="5.500" fill="#0d0d0d" />
    </g>
    <g filter="url(#mouse)">
      <rect x="158" y="96" width="118" height="46" rx="23" fill="#fff" />
      <Logo x={183} y={119} size={25} />
      <text x="203" y="124" fontSize="14" fill="#0d0d0d" {...letters}>Waiting</text>
      <g fill="#8a8a8a"><rect x="258" y="113" width="3.500" height="12" rx="1.700" /><rect x="264" y="113" width="3.500" height="12" rx="1.700" /></g>
    </g>
  </svg>
);

/** From your window to your AI, with nobody in between. */
export const Straight = () => (
  <svg {...box}>
    <defs><Soft id="straight" /></defs>
    <path d="M112 92h92" stroke="#c3d4f7" strokeWidth="4" strokeLinecap="round" strokeDasharray="1 11" />
    <Fall id="between" d="M108 92.100 168 92" width={7} />
    <g filter="url(#straight)">
      <rect x="24" y="44" width="98" height="96" rx="18" fill="#fff" />
      <path d="M24 62a18 18 0 0 1 18-18h62a18 18 0 0 1 18 18v4H24Z" fill="#2f6bff" />
      <g fill="#fff" opacity="0.9"><circle cx="40" cy="55" r="3" /><circle cx="50" cy="55" r="3" /><circle cx="60" cy="55" r="3" /></g>
      <g fill="#d4dff5"><rect x="38" y="80" width="54" height="7" rx="3.500" /><rect x="38" y="97" width="70" height="7" rx="3.500" /><rect x="38" y="114" width="40" height="7" rx="3.500" /></g>
    </g>
    <Star x={172} y={92} size={34} />
    <g filter="url(#straight)">
      <rect x="206" y="54" width="76" height="76" rx="24" fill="#0d0d0d" />
      <path d="M226 78a8 8 0 0 1 8-8h20a8 8 0 0 1 8 8v16a8 8 0 0 1-8 8h-9l-9 9v-9h-2a8 8 0 0 1-8-8Z" fill="#fff" />
      <g fill="#0d0d0d"><circle cx="236" cy="86" r="2.700" /><circle cx="244" cy="86" r="2.700" /><circle cx="252" cy="86" r="2.700" /></g>
    </g>
  </svg>
);

/** A voice that turns into words, and never leaves the computer. */
export const Stays = () => (
  <svg {...box}>
    <defs>
      <Soft id="stays" />
      <linearGradient id="glass" x1="0" y1="0" x2="1" y2="1"><stop stopColor="#4f83ff" /><stop offset="1" stopColor="#1a4fe0" /></linearGradient>
    </defs>
    <g filter="url(#stays)">
      <rect x="56" y="22" width="188" height="118" rx="16" fill="#0d0d0d" />
      <rect x="63" y="29" width="174" height="104" rx="10" fill="url(#glass)" />
      <path d="M36 142h228l-7 12a9 9 0 0 1-8 4.500H51a9 9 0 0 1-8-4.500Z" fill="#dfe6f3" />
      <path d="M128 142h44l-3 5h-38Z" fill="#b9c6de" />
    </g>
    <Voice x={82} y={81} bars={[12, 30, 48, 24, 40, 16]} gap={9} width={5} fill="#fff" />
    <path d="M142 81h14m-5-5 5 5-5 5" fill="none" stroke="#b9ceff" strokeWidth="3" strokeLinecap="round" strokeLinejoin="round" />
    <g fill="#fff"><rect x="168" y="64" width="50" height="7" rx="3.500" /><rect x="168" y="78" width="38" height="7" rx="3.500" /><rect x="168" y="92" width="45" height="7" rx="3.500" /></g>
    <g filter="url(#stays)">
      <circle cx="244" cy="134" r="23" fill="#fff" />
      <rect x="233.500" y="131" width="21" height="16" rx="5" fill="#2f6bff" />
      <path d="M238 131v-5a6 6 0 0 1 12 0v5" fill="none" stroke="#2f6bff" strokeWidth="3.400" />
    </g>
  </svg>
);
