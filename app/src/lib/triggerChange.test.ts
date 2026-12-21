import { describe, expect, it } from 'vitest';
import { newTriggerSql, TriggerForm, type TriggerBackend } from './triggerChange.svelte';
import type { TriggerChange, TriggerInfo } from './types';

const trigger: TriggerInfo = {
  name: 'audit',
  definition: 'CREATE TRIGGER audit AFTER INSERT ON s.t EXECUTE PROCEDURE f()',
  timing: 'AFTER (statement)',
  events: 'INSERT',
  function: 's.f',
  enabled: true,
};

class FakeTriggers implements TriggerBackend {
  applied: TriggerChange[] = [];
  refusal = '';
  async script(change: TriggerChange) {
    if (this.refusal) throw new Error(this.refusal);
    return change.action;
  }
  async apply(change: TriggerChange) {
    this.applied.push(change);
  }
}

describe('TriggerForm', () => {
  it('quotes the table in the new trigger template', () => {
    expect(newTriggerSql('geo', 'a"b')).toContain('ON "geo"."a""b"');
  });

  it('edits from the current definition and sends the old name', async () => {
    const backend = new FakeTriggers();
    const form = TriggerForm.forTrigger(backend, 'replace', trigger, false);
    expect(form.sql).toBe(`${trigger.definition};`);
    await form.refresh();
    expect(await form.run()).toBe(true);
    expect(backend.applied[0]).toMatchObject({ action: 'replace', name: 'audit' });
  });

  it('has nothing to run when the statement is refused', async () => {
    const backend = new FakeTriggers();
    backend.refusal = 'expected CREATE TRIGGER';
    const form = new TriggerForm(backend, 'create', '', 'drop table x', false);
    await form.refresh();
    expect(form.error).toContain('expected CREATE TRIGGER');
    expect(await form.run()).toBe(false);
  });

  it('asks for the typed name to drop on production', async () => {
    const form = TriggerForm.forTrigger(new FakeTriggers(), 'drop', trigger, true);
    await form.refresh();
    expect(form.canRun).toBe(false);
    form.typed = 'audit';
    expect(form.canRun).toBe(true);
  });
});
