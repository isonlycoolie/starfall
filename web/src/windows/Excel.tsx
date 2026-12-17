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

