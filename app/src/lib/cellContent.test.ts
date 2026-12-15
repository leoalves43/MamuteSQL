import { describe, expect, it } from 'vitest';
import {
  decodeUtf8,
  hexDump,
  imageMime,
  parseByteaHex,
  prettyJson,
  prettyXml,
  sniffKind,
  toBase64,
} from './cellContent';

const bytes = (...values: number[]) => new Uint8Array(values);

describe('parseByteaHex', () => {
  it('decodes Postgres bytea text and refuses anything else', () => {
    expect(parseByteaHex('\\x00ff10')).toEqual(bytes(0, 255, 16));
    expect(parseByteaHex('\\x')).toEqual(bytes());
    expect(parseByteaHex('\\xabc')).toBeNull(); // odd digit count
    expect(parseByteaHex('hello')).toBeNull();
    expect(parseByteaHex('\\xZZ')).toBeNull();
  });
});

describe('sniffKind', () => {
  it('recognizes image and pdf signatures', () => {
    expect(sniffKind(bytes(0x89, 0x50, 0x4e, 0x47, 1))).toBe('png');
    expect(sniffKind(bytes(0xff, 0xd8, 0xff, 0xe0))).toBe('jpeg');
    expect(sniffKind(bytes(0x47, 0x49, 0x46, 0x38, 0x39))).toBe('gif');
    expect(sniffKind(bytes(0x25, 0x50, 0x44, 0x46))).toBe('pdf');
    const webp = [...'RIFF'].map((c) => c.charCodeAt(0));
    webp.push(0, 0, 0, 0, ...[...'WEBP'].map((c) => c.charCodeAt(0)));
    expect(sniffKind(new Uint8Array(webp))).toBe('webp');
  });
  it('separates text from binary', () => {
    expect(sniffKind(new TextEncoder().encode('olá, mundo'))).toBe('text');
    expect(sniffKind(bytes(0x61, 0x00, 0x62))).toBe('binary');
    expect(sniffKind(bytes(0xc3, 0x28))).toBe('binary'); // invalid UTF-8
    expect(decodeUtf8(bytes(0xc3, 0xa1))).toBe('á');
  });
  it('maps only images to a mime type', () => {
    expect(imageMime('png')).toBe('image/png');
    expect(imageMime('pdf')).toBeNull();
  });
});

describe('toBase64', () => {
  it('matches btoa and survives inputs larger than one chunk', () => {
    expect(toBase64(bytes(104, 105))).toBe('aGk=');
    const big = new Uint8Array(100_000).fill(65);
    expect(atob(toBase64(big))).toHaveLength(100_000);
  });
});

describe('pretty printers', () => {
  it('formats JSON objects and arrays, rejecting scalars and broken text', () => {
    expect(prettyJson('{"a":1}')).toBe('{\n  "a": 1\n}');
    expect(prettyJson('[1,2]')).toBe('[\n  1,\n  2\n]');
    expect(prettyJson('42')).toBeNull();
    expect(prettyJson('{oops')).toBeNull();
  });
  it('indents XML by depth and ignores non-XML', () => {
    expect(prettyXml('<a><b>x</b><c/></a>')).toBe('<a>\n  <b>x</b>\n  <c/>\n</a>');
    expect(prettyXml('plain')).toBeNull();
  });
});

describe('hexDump', () => {
  it('prints offset, hex and ascii, and notes what it cut', () => {
    const line = hexDump(new TextEncoder().encode('Hi\n'));
    expect(line).toBe(`00000000  ${'48 69 0a'.padEnd(47)}  |Hi.|`);
    const cut = hexDump(new Uint8Array(20), 16);
    expect(cut.split('\n')).toHaveLength(2);
    expect(cut.endsWith('… 4 more bytes')).toBe(true);
  });
});
