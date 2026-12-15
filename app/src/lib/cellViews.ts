import {
  decodeUtf8,
  hexDump,
  imageMime,
  parseByteaHex,
  prettyJson,
  prettyXml,
  sniffKind,
  toBase64,
  type ContentKind,
} from './cellContent';

export type ViewMode = 'text' | 'json' | 'xml' | 'image' | 'hex';

export interface CellViews {
  kind: ContentKind;
  byteCount: number | null;
  /** Modes that make sense for this value, best first. */
  modes: ViewMode[];
  text: string;
  json: string | null;
  xml: string | null;
  imageUrl: string | null;
  hex: string | null;
}

/** Everything the viewer can show for `value`; bytea hex is decoded, other text is shown as is. */
export function buildViews(value: string): CellViews {
  const bytes = parseByteaHex(value);
  if (bytes) return fromBytes(bytes);
  return fromText(value, 'text', null);
}

function fromBytes(bytes: Uint8Array): CellViews {
  const kind = sniffKind(bytes);
  const mime = imageMime(kind);
  const decoded = kind === 'text' ? decodeUtf8(bytes) : null;
  const views = fromText(decoded ?? '', kind, bytes.length);
  const imageUrl = mime ? `data:${mime};base64,${toBase64(bytes)}` : null;
  const modes: ViewMode[] = [...(imageUrl ? (['image'] as const) : []), ...views.modes];
  return {
    ...views,
    imageUrl,
    hex: hexDump(bytes),
    modes: [...modes.filter((m) => m !== 'hex'), 'hex'],
  };
}

function fromText(text: string, kind: ContentKind, byteCount: number | null): CellViews {
  const json = prettyJson(text);
  const xml = json ? null : prettyXml(text);
  const hasText = text !== '' || kind === 'text';
  const modes: ViewMode[] = [
    ...(json ? (['json'] as const) : []),
    ...(xml ? (['xml'] as const) : []),
    ...(hasText ? (['text'] as const) : []),
  ];
  return { kind, byteCount, modes, text, json, xml, imageUrl: null, hex: null };
}
