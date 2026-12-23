import { describe, expect, it } from 'vitest';
import { ServerConfig } from './serverConfig.svelte';
import { demoServerConfig } from './serverConfigMock';

const window = () => new ServerConfig(demoServerConfig(), { serverId: 's', database: 'd' });

describe('ServerConfig', () => {
  it('shows the statement first and runs it only on apply', async () => {
    const config = window();
    await config.loadSettings();
    config.filter = 'sorts';
    expect(config.shown.map((s) => s.name)).toEqual(['work_mem']);
    config.choose(config.shown[0]!);
    await config.prepare('8MB');
    expect(config.pending?.script).toContain("SET work_mem = '8MB'");
    expect(config.chosen?.value).toBe('4MB');
    await config.apply();
    expect([config.chosen?.value, config.pending]).toEqual(['8MB', null]);
  });

  it('lists the settings waiting for a restart', async () => {
    const config = window();
    await config.loadSettings();
    config.choose(config.settings.find((s) => s.name === 'max_connections')!);
    await config.prepare('200');
    await config.apply();
    expect(config.restartPending).toEqual(['max_connections']);
  });

  it('keeps the typed pg_hba when the save fails, and names the backup when it works', async () => {
    const config = window();
    await config.loadHba();
    expect(config.hbaChanged).toBe(false);
    config.hbaText = 'nonsense';
    await config.saveHba();
    expect([config.hbaText, config.hbaChanged]).toEqual(['nonsense', true]);
    expect(config.error).toContain('rejects');
    config.hbaText = 'local all all trust\n';
    await config.saveHba();
    expect([config.error, config.hbaChanged]).toEqual(['', false]);
    expect(config.backup).toContain('.mamutesql.bak');
  });
});
