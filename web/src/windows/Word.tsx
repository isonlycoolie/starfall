import { Frame } from "./Frame";
import { Clipboard, Coloured, Combo, Down, Glyph, Group, Lines, Ribbon, Tool } from "./Ribbon";
import styles from "./word.module.css";

export type Document = { title: string; text: string; heading: boolean };

export const WORD = { x: 100, y: 24, width: 1080, height: 624 };
export const heading = { x: WORD.x + 8 + 110 + 296 + 182 + 250, y: WORD.y + 76 + 34 };
export const page = { x: WORD.x + 800, y: WORD.y + 420 };

export function Word({ title, text, heading: styled }: Document) {
  const words = `${title} ${text}`.trim().split(/\s+/).filter(Boolean).length;
  const paragraphs = text.split("\n");
  return (
    <Frame at={WORD}>
      <Ribbon title="Document1  -  Word" colour="#185abd" tabs={["File", "Home", "Insert", "Design", "Layout", "References", "Mailings", "Review", "View", "Help"]}>
        <Clipboard />
        <Group name="Font" width={296}>
          <Combo at={[8, 3]} width={128}>Calibri (Body)</Combo>
          <Combo at={[139, 3]} width={43}>12</Combo>
          <Tool at={[186, 2]}><big>A</big></Tool>
          <Tool at={[212, 2]}>A</Tool>
          <Tool at={[238, 2]}>Aa<Down /></Tool>
          <Tool at={[8, 34]}><b>B</b></Tool>
          <Tool at={[34, 34]}><i>I</i></Tool>
          <Tool at={[60, 34]}><u>U</u><Down /></Tool>
          <Tool at={[98, 34]}><s>ab</s></Tool>
          <Tool at={[126, 34]}>x₂</Tool>
          <Tool at={[152, 34]}>x²</Tool>
          <Tool at={[182, 34]}><Coloured colour="transparent"><b style={{ color: "#1c6dd0" }}>A</b></Coloured><Down /></Tool>
          <Tool at={[218, 34]}><Coloured colour="#ffee00"><Glyph d="m9 2 4 4-5 5H5V8zM3 13h3" /></Coloured><Down /></Tool>
          <Tool at={[256, 34]}><Coloured colour="#e3000b">A</Coloured><Down /></Tool>
        </Group>
        <Group name="Paragraph" width={182}>
          <Tool at={[6, 0]}><Glyph d="M6 3h8M6 8h8M6 13h8M2.500 3h.1M2.500 8h.1M2.500 13h.1" /><Down /></Tool>
          <Tool at={[46, 0]}><Glyph d="M6 3h8M6 8h8M6 13h8M2 2.500h1v2M2 7.500h1.500L2 9.500h1.500M2 12h1.500v2H2" /><Down /></Tool>
          <Tool at={[92, 0]}><Glyph d="M7 4h7M7 8h7M7 12h7M4 6 2 8l2 2" /></Tool>
          <Tool at={[118, 0]}><Glyph d="M7 4h7M7 8h7M7 12h7M2 6l2 2-2 2" /></Tool>
          <Tool at={[6, 26]} on><Lines to="left" /></Tool>
          <Tool at={[33, 26]}><Lines to="middle" /></Tool>
          <Tool at={[60, 26]}><Lines to="right" /></Tool>
          <Tool at={[87, 26]}><Lines to="full" /></Tool>
          <Tool at={[118, 26]}><Glyph d="M8 4h6M8 8h6M8 12h6M4 3v10M2 5l2-2 2 2M2 11l2 2 2-2" /><Down /></Tool>
          <Tool at={[6, 52]}><Glyph d="m7 2 6 5-5 5-5-5zM2 14h12" /><Down /></Tool>
          <Tool at={[46, 52]}><Glyph d="M2.500 2.500h11v11h-11zM8 2.500v11M2.500 8h11" /><Down /></Tool>
          <Tool at={[92, 52]}>A↓</Tool>
          <Tool at={[122, 52]}>¶</Tool>
        </Group>
        <Group name="Styles" width={352}>
          <div className={styles.styles}>
            <span data-on={!styled}>Normal</span>
            <span>No Spacing</span>
            <span data-on={styled} className={styles.headingStyle}>Heading</span>
          </div>
        </Group>
        <Group name="Editing" width={100}>
          <Tool at={[26, 6]}><Glyph d="M10.500 10.500 14 14M6.800 12a5.200 5.200 0 1 1 0-10.400 5.200 5.200 0 0 1 0 10.400Z" />Find</Tool>
        </Group>
      </Ribbon>
      <div className={styles.desk}>
        <div className={styles.page}>
          {(title || !text) && (
            <p className={styles.title} data-styled={styled}>
              {title}
              {!text && <i />}
            </p>
          )}
          {text && paragraphs.map((p, i) => (
            <p key={i}>
              {p}
              {i === paragraphs.length - 1 && <i />}
            </p>
          ))}
        </div>
      </div>
      <div className={styles.status}>
        <span>Page 1 of 1</span>
        <span>{words} words</span>
        <span>Accessibility: Good to go</span>
        <span className={styles.zoom}>100%</span>
      </div>
    </Frame>
  );
}
