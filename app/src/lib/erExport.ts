// Spec 016, AC125: the diagram as an SVG document (and from it a PNG). Written from the data
// rather than copied from the screen, so it does not depend on the stylesheet being loaded.
import type { DiagramBox } from './erFilter';
import {
  HEADER_HEIGHT,
  NAME_MAX,
  ROW_HEIGHT,
  TYPE_MAX,
  linkPath,
  truncate,
  type PlacedBox,
} from './erLayout';

/** Plain colors, read from the theme by the caller. */
export interface ExportColors {
  background: string;
  box: string;
  outline: string;
  header: string;
  text: string;
  muted: string;
  primary: string;
  foreign: string;
  line: string;
}

export interface ExportLine {
  from: string;
  to: string;
}

const MARGIN = 24;

const escapeXml = (text: string): string =>
  text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');

export function diagramBounds(boxes: PlacedBox[]): {
  x: number;
  y: number;
  width: number;
  height: number;
} {
  if (boxes.length === 0) return { x: 0, y: 0, width: 2 * MARGIN, height: 2 * MARGIN };
  const left = Math.min(...boxes.map((box) => box.x));
  const top = Math.min(...boxes.map((box) => box.y));
  const right = Math.max(...boxes.map((box) => box.x + box.width));
  const bottom = Math.max(...boxes.map((box) => box.y + box.height));
  return {
    x: left - MARGIN,
    y: top - MARGIN,
    width: right - left + 2 * MARGIN,
    height: bottom - top + 2 * MARGIN,
  };
}

function boxSvg(placed: PlacedBox, info: DiagramBox, colors: ExportColors): string {
  const dash = info.external ? ' stroke-dasharray="5 4"' : '';
  const rows = info.columns.map((column, row) => {
    const y = HEADER_HEIGHT + row * ROW_HEIGHT + 15;
    const keys =
      (column.primary_key
        ? `<text x="6" y="${y}" font-size="9" font-weight="700" fill="${colors.primary}">PK</text>`
        : '') +
      (column.foreign_key
        ? `<text x="22" y="${y}" font-size="9" font-weight="700" fill="${colors.foreign}">FK</text>`
        : '');
    const name = `<text x="42" y="${y}" font-family="monospace" fill="${colors.text}">${escapeXml(truncate(column.name, NAME_MAX))}</text>`;
    const type = `<text x="${placed.width - 8}" y="${y}" text-anchor="end" font-size="11" fill="${colors.muted}">${escapeXml(truncate(column.type_name, TYPE_MAX))}</text>`;
    return keys + name + type;
  });
  return (
    `<g transform="translate(${placed.x} ${placed.y})">` +
    `<rect width="${placed.width}" height="${placed.height}" rx="6" fill="${colors.box}" stroke="${colors.outline}" stroke-width="1.5"${dash}/>` +
    `<rect width="${placed.width}" height="${HEADER_HEIGHT}" rx="6" fill="${colors.header}"/>` +
    `<text x="10" y="${HEADER_HEIGHT / 2 + 4}" font-weight="600" fill="${colors.text}">${escapeXml(truncate(info.title, 26))}</text>` +
    rows.join('') +
    '</g>'
  );
}

/** The whole diagram as a standalone SVG document. */
export function diagramSvg(
  placed: PlacedBox[],
  infos: Map<string, DiagramBox>,
  lines: ExportLine[],
  colors: ExportColors,
): string {
  const bounds = diagramBounds(placed);
  const byId = new Map(placed.map((box) => [box.id, box]));
  const arrows = lines.flatMap(({ from, to }) => {
    const a = byId.get(from);
    const b = byId.get(to);
    if (!a || !b) return [];
    const path = linkPath(a, b);
    return [
      `<path d="${path}" fill="none" stroke="${colors.line}" stroke-width="1.4" marker-end="url(#arrow)"/>`,
    ];
  });
  const boxes = placed.flatMap((box) => {
    const info = infos.get(box.id);
    return info ? [boxSvg(box, info, colors)] : [];
  });
  return (
    `<svg xmlns="http://www.w3.org/2000/svg" width="${bounds.width}" height="${bounds.height}" ` +
    `viewBox="${bounds.x} ${bounds.y} ${bounds.width} ${bounds.height}" font-family="sans-serif" font-size="12">` +
    `<defs><marker id="arrow" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="8" markerHeight="8" orient="auto">` +
    `<path d="M 0 0 L 10 5 L 0 10 z" fill="${colors.line}"/></marker></defs>` +
    `<rect x="${bounds.x}" y="${bounds.y}" width="${bounds.width}" height="${bounds.height}" fill="${colors.background}"/>` +
    arrows.join('') +
    boxes.join('') +
    '</svg>'
  );
}

/** The theme's colors as the browser resolved them. */
export function themeColors(style: CSSStyleDeclaration): ExportColors {
  const read = (name: string) => style.getPropertyValue(name).trim();
  return {
    background: read('--bg-base'),
    box: read('--bg-raised'),
    outline: read('--border-subtle'),
    header: read('--bg-hover'),
    text: read('--text-primary'),
    muted: read('--text-muted'),
    primary: read('--cor-atencao'),
    foreign: read('--cor-destaque'),
    line: read('--cor-controle'),
  };
}

/** Draws `svg` (twice the size, for sharpness) and puts it on the clipboard as a PNG. */
export async function copySvgAsImage(
  svg: string,
  size: { width: number; height: number },
): Promise<void> {
  const scale = 2;
  const url = URL.createObjectURL(new Blob([svg], { type: 'image/svg+xml' }));
  try {
    const picture = await loadImage(url);
    const canvas = document.createElement('canvas');
    canvas.width = size.width * scale;
    canvas.height = size.height * scale;
    canvas.getContext('2d')?.drawImage(picture, 0, 0, canvas.width, canvas.height);
    const png = await new Promise<Blob | null>((done) => canvas.toBlob(done, 'image/png'));
    if (!png) throw new Error('the browser could not make a PNG of the diagram');
    await navigator.clipboard.write([new ClipboardItem({ 'image/png': png })]);
  } finally {
    URL.revokeObjectURL(url);
  }
}

const loadImage = (url: string): Promise<HTMLImageElement> =>
  new Promise((done, fail) => {
    const picture = new Image();
    picture.onload = () => done(picture);
    picture.onerror = () => fail(new Error('the browser could not read the diagram image'));
    picture.src = url;
  });
