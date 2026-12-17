import { Frame } from "./Frame";
import { Clipboard, Coloured, Combo, Down, Glyph, Group, Lines, Ribbon, Tool } from "./Ribbon";
import styles from "./excel.module.css";

export type Cell = { text: string; number?: boolean };

export type Sheet = {
  /** The name of the file. */
  title?: string;
  /** Row by row. Only what has been typed is there. */
  cells: Cell[][];
  selected: { column: number; row: number; columns?: number; rows?: number };
  formula: string;
  bold: number[];
  filled: number[];
  /** Columns made as wide as what is in them. */
  fits: boolean;
  pressed: "" | "bold" | "fill" | "money" | "sum";
};

/** Zoomed in, the way people do to show something. */
const ROW = 28;
const HEAD = 44;
const usual = 96;
const fitting = [176, 128, 112, 124];
const letters = "ABCDEFGHIJKLMNOPQ".split("");
const ROWS = 17;

export const EXCEL = { x: 90, y: 24, width: 1100, height: 624 };

const TOP = EXCEL.y + 46 + 29 + 96 + 40 + 26;

/** The middle of a cell, for the pointer. */
export function cellAt(column: number, row: number) {
  const widths = letters.map((_, i) => fitting[i] ?? usual);
  const left = widths.slice(0, column).reduce((a, b) => a + b, 0);
  return { x: EXCEL.x + HEAD + left + widths[column] / 2, y: TOP + row * ROW + 15 };
}

/** Where the tools of the ribbon are. */
export const tools = {
  bold: { x: EXCEL.x + 8 + 110 + 20, y: EXCEL.y + 76 + 5 + 46 },
  fill: { x: EXCEL.x + 8 + 110 + 142, y: EXCEL.y + 76 + 5 + 46 },
  money: { x: EXCEL.x + 8 + 110 + 232 + 196 + 20, y: EXCEL.y + 76 + 5 + 42 },
};

export function Excel({ title = "Book1", cells, selected, formula, bold, filled, fits, pressed }: Sheet) {
  const widths = letters.map((_, i) => (fits && fitting[i]) || usual);
  const left = (column: number) => widths.slice(0, column).reduce((a, b) => a + b, 0);
  const { column, row, columns = 1, rows = 1 } = selected;
  const within = (i: number, from: number, count: number) => i >= from && i < from + count;

  return (
    <Frame at={EXCEL}>
      <Ribbon title={`${title}  -  Excel`} colour="#107c41" tabs={["File", "Home", "Insert", "Draw", "Page Layout", "Formulas", "Data", "Review", "View", "Help"]}>
        <Clipboard />
        <Group name="Font" width={232}>
          <Combo at={[8, 3]} width={124}>Calibri</Combo>
          <Combo at={[135, 3]} width={43}>11</Combo>
          <Tool at={[182, 2]}><big>A</big></Tool>
          <Tool at={[206, 2]}>A</Tool>
          <Tool at={[8, 34]} on={pressed === "bold"}><b>B</b></Tool>
          <Tool at={[34, 34]}><i>I</i></Tool>
          <Tool at={[60, 34]}><u>U</u><Down /></Tool>
          <Tool at={[96, 34]}><Glyph d="M2.500 2.500h11v11h-11zM8 2.500v11M2.500 8h11" /><Down /></Tool>
          <Tool at={[134, 34]} on={pressed === "fill"}>
            <Coloured colour="#cfe3ff"><Glyph d="m7 2 6 5-5 5-5-5zM14 9v2" /></Coloured>
            <Down />
          </Tool>
          <Tool at={[176, 34]}><Coloured colour="#e3000b">A</Coloured><Down /></Tool>
        </Group>
        <Group name="Alignment" width={196}>
          <Tool at={[8, 2]}><Glyph d="M2 3h12M4 6h8" /></Tool>
          <Tool at={[34, 2]}><Glyph d="M2 6.500h12M4 9.500h8" /></Tool>
          <Tool at={[60, 2]} on><Glyph d="M4 10h8M2 13h12" /></Tool>
          <Tool at={[92, 2]}><Glyph d="m3 13 10-10M9 3h4v4" /><Down /></Tool>
          <Tool at={[144, 2]}>ab<Glyph d="M2 4h9a3 3 0 0 1 0 6H6m2-2-2 2 2 2" /></Tool>
          <Tool at={[8, 34]}><Lines to="left" /></Tool>
          <Tool at={[34, 34]}><Lines to="middle" /></Tool>
          <Tool at={[60, 34]}><Lines to="right" /></Tool>
          <Tool at={[88, 34]}><Glyph d="M7 4h7M7 8h7M7 12h7M4 6 2 8l2 2" /></Tool>
          <Tool at={[114, 34]}><Glyph d="M7 4h7M7 8h7M7 12h7M2 6l2 2-2 2" /></Tool>
          <Tool at={[144, 34]}><Glyph d="M2 3h12v10H2zM4.500 8h7M6 6.500 4.500 8 6 9.500M10 6.500 11.500 8 10 9.500" fill="#dceaf8" /><Down /></Tool>
        </Group>
        <Group name="Number" width={118}>
          <Combo at={[9, 1]} width={98}>{pressed === "money" ? "Currency" : "General"}</Combo>
          <Tool at={[8, 30]} on={pressed === "money"}>$<Down /></Tool>
          <Tool at={[48, 30]}>%</Tool>
          <Tool at={[76, 30]}><b>,</b></Tool>
          <Tool at={[8, 54]}><small>←.0</small></Tool>
          <Tool at={[42, 54]}><small>.00→</small></Tool>
        </Group>
        <Group name="Styles" width={182}>
          <Tool at={[8, 1]}><Glyph d="M2 2h12v12H2zM2 6h12M2 10h12M6 2v12" fill="#f8d4d0" />Conditional Formatting <Down /></Tool>
          <Tool at={[8, 26]}><Glyph d="M2 2h12v12H2zM2 6h12M2 10h12M6 2v12" fill="#d5e6f7" />Format as Table <Down /></Tool>
          <Tool at={[8, 51]}><Glyph d="M2 2h12v12H2zM2 6h12M6 2v12" fill="#d5e6f7" />Cell Styles <Down /></Tool>
        </Group>
        <Group name="Cells" width={108}>
          <Tool at={[8, 1]}><Glyph d="M2 3h9v10H2zM2 8h9M14 6v4M12 8h4" fill="#d5e6f7" />Insert <Down /></Tool>
          <Tool at={[8, 26]}><Glyph d="M2 3h9v10H2zM2 8h9M12 8h3" fill="#f8d4d0" />Delete <Down /></Tool>
          <Tool at={[8, 51]}><Glyph d="M2 3h12v10H2zM2 7h12M7 3v10" fill="#d5e6f7" />Format <Down /></Tool>
        </Group>
        <Group name="Editing" width={164}>
          <Tool at={[8, 1]} on={pressed === "sum"}><Glyph d="M12 4V2.500H4L8.500 8 4 13.500h8V12" /><Down /></Tool>
          <Tool at={[8, 26]}><Glyph d="M2.500 2.500h11v11h-11zM8 5v6M5.500 8.500 8 11l2.500-2.500" /><Down /></Tool>
          <Tool at={[8, 51]}><Glyph d="m6 13-4-4 7-7 5 5-6 6H6Zm-1-7 5 5" fill="#ead6f6" /><Down /></Tool>
          <Tool at={[50, 8]}>Sort &amp;<br />Filter</Tool>
          <Tool at={[100, 8]}>Find &amp;<br />Select</Tool>
        </Group>
      </Ribbon>

      <div className={styles.formula}>
        <span className={styles.ref}>{letters[column]}{row + 1}<Down /></span>
        <span className={styles.fx}><i>fx</i></span>
        <span className={styles.value}>{formula}</span>
      </div>

      <div className={styles.sheet}>
        <div className={styles.columns}>
          {letters.map((letter, i) => (
            <span key={letter} style={{ width: widths[i] }} data-on={within(i, column, columns)}>{letter}</span>
          ))}
        </div>
        <div className={styles.rows}>
          {Array.from({ length: ROWS }, (_, i) => (
            <span key={i} data-on={within(i, row, rows)}>{i + 1}</span>
          ))}
        </div>
        <div className={styles.grid}>
          {letters.map((letter, i) => <i key={letter} style={{ left: left(i + 1) - 1 }} />)}
          {filled.map((r) => <b key={r} style={{ top: r * ROW, width: left(cells[0]?.length ?? 4) - 1 }} />)}
          {cells.map((line, r) =>
            line.map((cell, c) => (
              <span key={`${r}-${c}`} data-number={cell.number} data-bold={bold.includes(r)} style={{ left: left(c), top: r * ROW, width: widths[c] }}>
                {cell.text}
              </span>
            )),
          )}
          <em style={{ left: left(column) - 1, top: row * ROW - 1, width: widths.slice(column, column + columns).reduce((a, b) => a + b, 0) + 1, height: rows * ROW + 1 }} />
        </div>
      </div>

      <div className={styles.sheets}><b>Sheet1</b><span>+</span></div>
      <div className={styles.status}><span>Ready</span><span>Accessibility: Good to go</span><span className={styles.zoom}>140%</span></div>
    </Frame>
  );
}
