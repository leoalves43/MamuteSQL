import { language } from './lib/i18n/index.svelte';

// Tests assert English text; the machine's own language must never change their outcome.
language.set('en');
