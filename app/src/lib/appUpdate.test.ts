import { describe, expect, it } from 'vitest';
import { AppUpdate, type UpdateBackend, type UpdateInfo } from './appUpdate.svelte';

const newer: UpdateInfo = { version: '1.3.0', notes: 'n', canInstall: true, url: 'u' };

class FakeUpdateBackend implements UpdateBackend {
  found: UpdateInfo | null = newer;
  failure = '';
  checks = 0;
  installs = 0;
  async check() {
    this.checks += 1;
    if (this.failure) throw this.failure;
    return this.found;
  }
  async install(onProgress: (fraction: number | null) => void) {
    onProgress(0.5);
    if (this.failure) throw this.failure;
    this.installs += 1;
  }
}

class FakeContext {
  private readonly values = new Map<string, string>();
  time = 1_000_000_000_000;
  currentVersion = '1.2.0';
  allow = true;
  storage = {
    getItem: (key: string) => this.values.get(key) ?? null,
    setItem: (key: string, value: string) => void this.values.set(key, value),
  };
  now = () => this.time;
  mayClose = async () => this.allow;
}

const setup = () => ({ backend: new FakeUpdateBackend(), context: new FakeContext() });

describe('AppUpdate', () => {
  it('asks once a day and keeps showing what it found', async () => {
    const { backend, context } = setup();
    await new AppUpdate(backend, context).checkOnStart();
    const again = new AppUpdate(backend, context);
    await again.checkOnStart();
    expect([backend.checks, again.status, again.info?.version]).toEqual([1, 'available', '1.3.0']);
    context.time += 24 * 60 * 60 * 1000;
    await again.checkOnStart();
    expect(backend.checks).toBe(2);
  });

  it('forgets a found version once it is the one running', async () => {
    const { backend, context } = setup();
    await new AppUpdate(backend, context).checkOnStart();
    context.currentVersion = '1.3.0';
    const updated = new AppUpdate(backend, context);
    await updated.checkOnStart();
    expect(updated.status).toBe('idle');
  });

  it('stays quiet offline on start, but says why when asked', async () => {
    const { backend, context } = setup();
    backend.failure = 'offline';
    const update = new AppUpdate(backend, context);
    await update.checkOnStart();
    expect([update.status, update.error]).toEqual(['idle', '']);
    await update.checkNow();
    expect([update.status, update.error]).toEqual(['failed', 'offline']);
  });

  it('does not check on start when turned off, and remembers that', async () => {
    const { backend, context } = setup();
    new AppUpdate(backend, context).setAuto(false);
    const update = new AppUpdate(backend, context);
    await update.checkOnStart();
    expect([update.auto, backend.checks]).toEqual([false, 0]);
  });

  it('installs only when the app may close, and reports a bad download', async () => {
    const { backend, context } = setup();
    const update = new AppUpdate(backend, context);
    await update.checkNow();
    context.allow = false;
    await update.install();
    expect([backend.installs, update.status]).toEqual([0, 'available']);
    context.allow = true;
    backend.failure = 'bad signature';
    await update.install();
    expect([update.status, update.error, update.progress]).toEqual([
      'failed',
      'bad signature',
      0.5,
    ]);
  });

  it('never installs where the system owns the package', async () => {
    const { backend, context } = setup();
    backend.found = { ...newer, canInstall: false };
    const update = new AppUpdate(backend, context);
    await update.checkNow();
    await update.install();
    expect(backend.installs).toBe(0);
  });
});
