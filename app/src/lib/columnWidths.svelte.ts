// The grid's column widths: what the owner dragged or fitted, for as long as the columns are the same.

export const DEFAULT_WIDTH = 180;
export const MIN_WIDTH = 40;
/** A megabyte of JSON in one cell must not make a column nobody can scroll across. */
export const MAX_WIDTH = 4000;
/** The cell's padding and border around its text. */
const CELL_EXTRA = 18;
/** The sort arrow and the filter funnel beside a column's name. */
const HEADER_EXTRA = 48;
/** Only the longest lines are measured: measuring 100k rows would freeze the window. */
const MEASURED = 20;

export type MeasureText = (text: string) => number;

const clamp = (width: number) => Math.min(MAX_WIDTH, Math.max(MIN_WIDTH, Math.ceil(width)));

/** The width that shows the name and every value whole. `fittedWidth('id', ['1'], measure)` */
export function fittedWidth(
  name: string,
  values: Iterable<string | null>,
  measure: MeasureText,
): number {
  let longest: string[] = [];
  let shortest = 0;
  for (const value of values) {
    for (const line of (value ?? 'NULL').split('\n')) {
      if (longest.length >= MEASURED && line.length <= shortest) continue;
      longest = [...longest, line].sort((a, b) => b.length - a.length).slice(0, MEASURED);
      shortest = longest.at(-1)!.length;
    }
  }
  const cells = Math.max(0, ...longest.map(measure)) + CELL_EXTRA;
  return clamp(Math.max(cells, measure(name) + HEADER_EXTRA));
}

/** The column under `x`, counted from the grid's left edge; null on the row numbers or past the end. */
export function columnAt(x: number, widths: number[], numberWidth: number): number | null {
  let right = numberWidth;
  if (x < right) return null;
  for (const [index, width] of widths.entries()) {
    right += width;
    if (x < right) return index;
  }
  return null;
}

/** Measures with the font of `element`; a fixed estimate where there is no canvas. */
export function textMeasure(element: HTMLElement): MeasureText {
  const context = document.createElement('canvas').getContext('2d');
  if (!context) return (text) => text.length * 8;
  const style = getComputedStyle(element);
  context.font = `${style.fontSize} ${style.fontFamily}`;
  return (text) => context.measureText(text).width;
}

export class ColumnWidths {
  private chosen = $state.raw<{ key: string; widths: number[] }>({ key: '', widths: [] });

  /** One width per column; a result with other columns starts from the default. */
  of(columns: string[]): number[] {
    const same = this.chosen.key === columns.join('\u0000');
    return columns.map((_, index) => (same && this.chosen.widths[index]) || DEFAULT_WIDTH);
  }

  set(columns: string[], index: number, width: number): void {
    const widths = this.of(columns);
    widths[index] = clamp(width);
    this.chosen = { key: columns.join('\u0000'), widths };
  }
}
