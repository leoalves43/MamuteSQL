import { api } from './api';
import { pickProvider, sqlForPrompt } from './aiProvider';
import type { AiProviderInfo, AiReply } from './types';

const AI_PROVIDER_KEY = 'mamutesql.aiProvider';

export interface AiContext {
  current_sql: string;
  last_error: string | null;
}

/** State of one query tab's AI panel. `new AiAssistant().toggle()` opens it. */
export class AiAssistant {
  open = $state(false);
  providers = $state<AiProviderInfo[]>([]);
  providerId = $state<string | null>(null);
  busy = $state(false);
  reply = $state<AiReply | null>(null);
  error = $state('');

  async toggle(): Promise<void> {
    this.open = !this.open;
    if (!this.open || this.providers.length > 0) return;
    try {
      this.providers = await api.aiProviders();
      this.providerId = pickProvider(this.providers, localStorage.getItem(AI_PROVIDER_KEY));
    } catch (failure) {
      this.error = String(failure);
    }
  }

  choose(id: string): void {
    this.providerId = id;
    localStorage.setItem(AI_PROVIDER_KEY, id);
  }

  async ask(task: string, connect: () => Promise<string>, context: () => AiContext): Promise<void> {
    if (!this.providerId) return;
    this.busy = true;
    this.error = '';
    try {
      const sessionId = await connect();
      const { current_sql, last_error } = context();
      this.reply = await api.aiAsk(sessionId, {
        provider_id: this.providerId,
        task,
        current_sql: sqlForPrompt(current_sql),
        last_error,
      });
    } catch (failure) {
      this.reply = null;
      this.error = String(failure);
    } finally {
      this.busy = false;
    }
  }
}
