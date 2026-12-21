import { describe, expect, it } from 'vitest';
import { constraintKind } from './constraintKind';

describe('constraint kind', () => {
  it('comes from the start of the definition', () => {
    expect(constraintKind('PRIMARY KEY (id)')).toBe('primary');
    expect(constraintKind('unique (a, b)')).toBe('unique');
    expect(constraintKind('FOREIGN KEY (a) REFERENCES t(id)')).toBe('foreign');
    expect(constraintKind("CHECK ((code <> ''))")).toBe('check');
    expect(constraintKind('TRIGGER x')).toBe('other');
  });
});
