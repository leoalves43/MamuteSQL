/** Decoding of a grid cell for the viewer: bytea hex, image sniffing, JSON/XML pretty text, hex dump. */

export type ContentKind = 'png' | 'jpeg' | 'gif' | 'webp' | 'pdf' | 'text' | 'binary';

const IMAGE_MIME: Partial<Record<ContentKind, string>> = {
  png: 'image/png',
  jpeg: 'image/jpeg',
  gif: 'image/gif',
  webp: 'image/webp',
};

/** Past this the hex dump stops; 64 KiB is plenty to identify a format and keeps the DOM small. */
export const HEX_DUMP_LIMIT = 64 * 1024;
const HEX_LINE = 16;
const MAGIC: { kind: ContentKind; bytes: number[] }[] = [
  { kind: 'png', bytes: [0x89, 0x50, 0x4e, 0x47] },
  { kind: 'jpeg', bytes: [0xff, 0xd8, 0xff] },
  { kind: 'gif', bytes: [0x47, 0x49, 0x46, 0x38] },
  { kind: 'pdf', bytes: [0x25, 0x50, 0x44, 0x46] },
];

/** `\x89504e47…` (how Postgres prints bytea) to bytes; null when the text is not that shape. */
export function parseByteaHex(text: string): Uint8Array | null {
  if (!/^\\x(?:[0-9a-fA-F]{2})*$/.test(text)) return null;
  const digits = text.slice(2);
  const bytes = new Uint8Array(digits.length / 2);
  for (let i = 0; i < bytes.length; i++) bytes[i] = parseInt(digits.slice(i * 2, i * 2 + 2), 16);
  return bytes;
}

const startsWith = (bytes: Uint8Array, magic: number[]) => magic.every((b, i) => bytes[i] === b);

function isWebp(bytes: Uint8Array): boolean {
  const ascii = (from: number, text: string) =>
    [...text].every((char, i) => bytes[from + i] === char.charCodeAt(0));
  return ascii(0, 'RIFF') && ascii(8, 'WEBP');
}

/** Decodes as UTF-8 only when it is valid and has no NUL byte (which marks binary data). */
export function decodeUtf8(bytes: Uint8Array): string | null {
  if (bytes.includes(0)) return null;
  try {
    return new TextDecoder('utf-8', { fatal: true }).decode(bytes);
  } catch {
    return null;
  }
}

export function sniffKind(bytes: Uint8Array): ContentKind {
  if (isWebp(bytes)) return 'webp';
  const known = MAGIC.find((entry) => startsWith(bytes, entry.bytes));
  if (known) return known.kind;
  return decodeUtf8(bytes) === null ? 'binary' : 'text';
}

export function imageMime(kind: ContentKind): string | null {
  return IMAGE_MIME[kind] ?? null;
}

/** Base64 of the bytes, in chunks so a large image does not overflow the argument limit. */
export function toBase64(bytes: Uint8Array): string {
  const CHUNK = 0x8000;
  let binary = '';
  for (let i = 0; i < bytes.length; i += CHUNK) {
    binary += String.fromCharCode(...bytes.subarray(i, i + CHUNK));
  }
  return btoa(binary);
}

export function prettyJson(text: string): string | null {
  const trimmed = text.trim();
  if (!/^[[{]/.test(trimmed)) return null;
  try {
    return JSON.stringify(JSON.parse(trimmed), null, 2);
  } catch {
    return null;
  }
}

/** Indents well-formed XML by tag depth; text that is not tag-shaped is returned as null. */
export function prettyXml(text: string): string | null {
  const trimmed = text.trim();
  if (!/^<[?!a-zA-Z]/.test(trimmed) || !trimmed.endsWith('>')) return null;
  let depth = 0;
  const lines = trimmed.replace(/>\s*</g, '>\n<').split('\n');
  return lines
    .map((line) => {
      const closing = /^<\//.test(line);
      if (closing) depth = Math.max(0, depth - 1);
      const indented = '  '.repeat(depth) + line;
      const opens = /^<[a-zA-Z][^>]*>$/.test(line) && !/\/>$/.test(line);
      if (opens) depth++;
      return indented;
    })
    .join('\n');
}

/** `offset  hex bytes  |ascii|` lines, at most `limit` bytes, with a trailing note when cut. */
export function hexDump(bytes: Uint8Array, limit = HEX_DUMP_LIMIT): string {
  const shown = bytes.subarray(0, limit);
  const lines: string[] = [];
  for (let at = 0; at < shown.length; at += HEX_LINE) {
    const chunk = shown.subarray(at, at + HEX_LINE);
    const hex = [...chunk].map((b) => b.toString(16).padStart(2, '0')).join(' ');
    const ascii = [...chunk].map((b) => (b >= 0x20 && b < 0x7f ? String.fromCharCode(b) : '.'));
    lines.push(
      `${at.toString(16).padStart(8, '0')}  ${hex.padEnd(HEX_LINE * 3 - 1)}  |${ascii.join('')}|`,
    );
  }
  if (bytes.length > limit) lines.push(`… ${bytes.length - limit} more bytes`);
  return lines.join('\n');
}
