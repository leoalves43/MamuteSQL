import { describe, expect, it } from 'vitest';
import { pickProvider, sqlForPrompt } from './aiProvider';
import type { AiProviderInfo } from './types';

const claude: AiProviderInfo = { id: 'claude-code', label: 'Claude Code', available: true };
const codex: AiProviderInfo = { id: 'codex', label: 'OpenAI Codex', available: true };

describe('pickProvider', () => {
  it('keeps the saved choice while it is available', () => {
    expect(pickProvider([claude, codex], 'codex')).toBe('codex');
  });

  it('falls back to the first available provider, or null when none is installed', () => {
    expect(pickProvider([{ ...codex, available: false }, claude], 'codex')).toBe('claude-code');
    expect(pickProvider([{ ...claude, available: false }], null)).toBeNull();
    expect(pickProvider([], 'x')).toBeNull();
  });
});

describe('sqlForPrompt', () => {
  it('sends null for blank editors and the text otherwise', () => {
    expect(sqlForPrompt('  \n')).toBeNull();
    expect(sqlForPrompt('select 1')).toBe('select 1');
  });
});
