import type { AiProviderInfo } from './types';

/** The saved choice when it is still installed, else the first installed one, else none. */
export function pickProvider(providers: AiProviderInfo[], savedId: string | null): string | null {
  const usable = providers.filter((provider) => provider.available);
  return usable.find((provider) => provider.id === savedId)?.id ?? usable[0]?.id ?? null;
}

/** The AI sees at most the text of the editor; an all-blank editor is sent as null. */
export function sqlForPrompt(editorText: string): string | null {
  return editorText.trim() ? editorText : null;
}
