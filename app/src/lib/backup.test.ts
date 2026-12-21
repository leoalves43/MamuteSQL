import { describe, expect, it } from 'vitest';
import { BackupForm, RestoreForm, TOOLS_FOLDER_KEY, TransferRun } from './backup.svelte';
import type { DumpRequest, JobTarget, RestoreRequest, TransferBackend } from './backupApi';

class FakeStore {
  private items = new Map<string, string>();
  getItem = (key: string) => this.items.get(key) ?? null;
  setItem = (key: string, value: string) => void this.items.set(key, value);
  removeItem = (key: string) => void this.items.delete(key);
}

class FakeTransfer implements TransferBackend {
  dumps: [JobTarget, DumpRequest][] = [];
  restores: [JobTarget, RestoreRequest][] = [];
  cancelled: string[] = [];
  failure: string | null = null;
  hold: Promise<void> = Promise.resolve();

  tools = async () => ({ folder: 'f', version: 190000, problem: null });
  async backup(target: JobTarget, request: DumpRequest, onLine: (line: string) => void) {
    this.dumps.push([target, request]);
    for (let i = 0; i < 250; i++) onLine(`line ${i}`);
    await this.hold;
    if (this.failure) throw this.failure;
  }
  async restore(target: JobTarget, request: RestoreRequest) {
    this.restores.push([target, request]);
    if (this.failure) throw this.failure;
    return { errors: 2 };
  }
  cancel = async (jobId: string) => void this.cancelled.push(jobId);
  pickRestoreFile = async () => null;
  pickToolsFolder = async () => null;
}

const server = { serverId: 's', database: 'loja', production: false };

function setup(production = false) {
  const backend = new FakeTransfer();
  const run = new TransferRun(backend, new FakeStore() as unknown as Storage, () => 'job-1');
  return { backend, run, at: { ...server, production } };
}

describe('backup form', () => {
  it('sends the chosen schemas and keeps only the last output lines', async () => {
    const { backend, run, at } = setup();
    const form = new BackupForm(at, run, 'public');
    expect(form.defaultName).toBe('loja-public.dump');
    form.file = 'x.dump';
    await form.start();
    expect(backend.dumps[0]?.[1].schemas).toEqual(['public']);
    expect(run.done).toBe(true);
    expect(run.lines).toHaveLength(200);
    expect(run.lines.at(-1)).toBe('line 249');
  });

  it('asks for the file again when the format changes', () => {
    const { run, at } = setup();
    const form = new BackupForm(at, run);
    form.file = 'x.dump';
    form.setFormat('plain');
    expect(form.canRun).toBe(false);
    expect(form.defaultName).toBe('loja.sql');
  });

  it('reports a cancelled run as cancelled, not as an error', async () => {
    const { backend, run, at } = setup();
    let release = () => {};
    backend.hold = new Promise((done) => (release = done));
    backend.failure = 'cancelled';
    const form = new BackupForm(at, run);
    form.file = 'x.dump';
    const running = form.start();
    await run.cancel();
    release();
    await running;
    expect(backend.cancelled).toEqual(['job-1']);
    expect([run.cancelled, run.error, run.done]).toEqual([true, '', false]);
  });
});

describe('restore form', () => {
  it('into a new database needs only its name outside production', async () => {
    const { backend, run, at } = setup();
    const form = new RestoreForm(at, run);
    form.file = 'a.dump';
    form.newName = ' copia ';
    form.clean = true;
    expect(await form.start()).toBe('copia');
    const [target, request] = backend.restores[0]!;
    expect(target.database).toBe('copia');
    expect(request).toEqual({
      file: 'a.dump',
      options: { clean: false, all_or_nothing: true },
      create_database: true,
    });
    expect(form.errors).toBe(2);
  });

  it('asks for the typed name on an existing database and on production', () => {
    const existing = setup();
    const form = new RestoreForm(existing.at, existing.run);
    form.file = 'a.sql';
    form.intoNew = false;
    expect(form.canRun).toBe(false);
    expect(form.canClean).toBe(false);
    form.typed = 'loja';
    expect(form.canRun).toBe(true);
    const prod = setup(true);
    const fresh = new RestoreForm(prod.at, prod.run);
    fresh.file = 'a.dump';
    fresh.newName = 'n';
    expect(fresh.canRun).toBe(false);
  });

  it('shows the failure and remembers the tools folder', async () => {
    const { backend, run, at } = setup();
    backend.failure = 'psql failed';
    const form = new RestoreForm(at, run);
    Object.assign(form, { file: 'a.dump', newName: 'n' });
    expect(await form.start()).toBeNull();
    expect(run.error).toBe('psql failed');
    run.useFolder('/pg/bin');
    const store = new FakeStore();
    store.setItem(TOOLS_FOLDER_KEY, '/pg/bin');
    expect(run.toolsFolder).toBe('/pg/bin');
    expect(new TransferRun(backend, store as unknown as Storage).toolsFolder).toBe('/pg/bin');
  });
});
