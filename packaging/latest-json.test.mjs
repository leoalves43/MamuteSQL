import assert from 'node:assert/strict';
import { test } from 'node:test';
import { buildManifest, latestNotes } from './latest-json.mjs';

const signatures = {
  'MamuteSQL_1.2.0_x64-setup.exe': 'exe\n',
  'MamuteSQL_1.2.0_x64_en-US.msi': 'msi-en',
  'MamuteSQL_1.2.0_x64_pt-BR.msi': 'msi-pt',
  'MamuteSQL_1.2.0_amd64.AppImage': 'appimage',
  'MamuteSQL_1.2.0_amd64.deb': 'deb',
};
const release = { version: '1.2.0', notes: 'n', date: '2026-12-21T00:00:00Z' };

test('points every installer kind at its own signed file of this version', () => {
  const { platforms } = buildManifest({ ...release, signatures });
  assert.equal(platforms['windows-x86_64-nsis'].signature, 'exe');
  assert.equal(platforms['windows-x86_64-msi'].signature, 'msi-pt');
  assert.equal(platforms['linux-x86_64'].signature, 'appimage');
  assert.equal(
    platforms['windows-x86_64'].url,
    'https://github.com/leoalves43/MamuteSQL/releases/download/v1.2.0/MamuteSQL_1.2.0_x64-setup.exe',
  );
});

test('refuses a release with an unsigned installer', () => {
  const { 'MamuteSQL_1.2.0_amd64.AppImage': _, ...incomplete } = signatures;
  assert.throws(() => buildManifest({ ...release, signatures: incomplete }), /linux-x86_64/);
});

test('takes the notes of the newest changelog section only', () => {
  const changelog = '# MamuteSQL 1.2.0\r\n\r\nNew.\r\n\r\n## Fixes\r\nx\r\n\r\n# MamuteSQL 1.1.0\r\nOld.';
  assert.equal(latestNotes(changelog), 'New.\n\n## Fixes\nx');
});
