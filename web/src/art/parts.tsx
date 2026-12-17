/** The star of the mark, in a box of 24. */
export const STAR = "M12 .6C13.9 7.6 16.4 10.1 23.4 12 16.4 13.9 13.9 16.4 12 23.4 10.1 16.4 7.6 13.9.6 12 7.6 10.1 10.1 7.6 12 .6Z";

type At = { x: number; y: number };

/** A star with its middle at a place. */
export const Star = ({ x, y, size = 24, fill = "#2f6bff" }: At & { size?: number; fill?: string }) => (
  <path d={STAR} fill={fill} transform={`translate(${x - size / 2} ${y - size / 2}) scale(${size / 24})`} />
);

/** The open ring with the star in its gap. */
export const Logo = ({ x, y, size }: At & { size: number }) => (
  <g transform={`translate(${x - size / 2} ${y - size / 2}) scale(${size / 100})`}>
    <path d="M87.22 45.43A37.5 37.5 0 1 1 54.57 12.78" fill="none" stroke="#2f6bff" strokeWidth="9" strokeLinecap="round" />
    <path d={STAR} fill="#2f6bff" transform="translate(54.5 1.5) scale(1.833)" />
  </g>
);

/** The white Windows pointer, with its tip at a place. */
export const Arrow = ({ x, y, size = 1 }: At & { size?: number }) => (
  <path d="M1 1v21.2l5-4.7 3.2 7.8 4-1.7-3.2-7.6h7L1 1Z" fill="#fff" stroke="#111" strokeWidth="1.3" strokeLinejoin="round" transform={`translate(${x} ${y}) scale(${size})`} />
);

/** A voice, as bars around a middle line. */
export const Voice = ({ x, y, bars, gap = 8, width = 4, fill = "#2f6bff" }: At & { bars: number[]; gap?: number; width?: number; fill?: string }) => (
  <g fill={fill}>
    {bars.map((h, i) => <rect key={i} x={x + i * gap} y={y - h / 2} width={width} height={h} rx={width / 2} />)}
  </g>
);

/** The streak a falling star leaves. Goes from nothing to blue. */
export const Fall = ({ id, d, width = 5 }: { id: string; d: string; width?: number }) => (
  <>
    <defs>
      <linearGradient id={id} gradientUnits="objectBoundingBox" x1="0" y1="0" x2="1" y2="0.6">
        <stop stopColor="#2f6bff" stopOpacity="0" />
        <stop offset="1" stopColor="#2f6bff" />
      </linearGradient>
    </defs>
    <path d={d} fill="none" stroke={`url(#${id})`} strokeWidth={width} strokeLinecap="round" />
  </>
);
