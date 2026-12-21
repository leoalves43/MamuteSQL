// Builds latest.json, the file installed copies read to find a newer release (spec 008).
// Usage: node packaging/latest-json.mjs <folder with installers and .sig files> [tag]
import { readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';

const DOWNLOADS = 'https://github.com/leoalves43/MamuteSQL/releases/download';

// The updater looks for `{os}-{arch}-{installer}`, then `{os}-{arch}`. The plain Linux entry lets
// deb, rpm and Arch installs learn of the release; they never install it (AC70). One .msi fits the
// manifest: pt-BR.
const TARGETS = {
  'windows-x86_64': /_x64-setup\.exe$/,
  'windows-x86_64-nsis': /_x64-setup\.exe$/,
  'windows-x86_64-msi': /_x64_pt-BR\.msi$/,
  'linux-x86_64': /_amd64\.AppImage$/,
  'linux-x86_64-appimage': /_amd64\.AppImage$/,
};

/** The newest section of the changelog, without its title. */
export function latestNotes(changelog) {
  const [, newest = ''] = changelog.replace(/\r\n/g, '\n').split(/^# .*$/m);
  return newest.trim();
}

/** `signatures` maps a file name to the content of its `.sig`. */
export function buildManifest({ version, notes, date, signatures }) {
  const platforms = Object.entries(TARGETS).map(([target, pattern]) => {
    const file = Object.keys(signatures).find((name) => pattern.test(name));
    if (!file) throw new Error(`expected a signed file matching ${pattern} for ${target}, got none`);
    const url = `${DOWNLOADS}/v${version}/${file}`;
    return [target, { url, signature: signatures[file].trim() }];
  });
  return { version, notes, pub_date: date, platforms: Object.fromEntries(platforms) };
}

function findSignatures(folder) {
  const files = readdirSync(folder, { recursive: true }).filter((name) => name.endsWith('.sig'));
  return Object.fromEntries(
    files.map((name) => [
      name.replace(/^.*[\\/]/, '').replace(/\.sig$/, ''),
      readFileSync(join(folder, name), 'utf8'),
    ]),
  );
}

function main(folder, tag) {
  const { version } = JSON.parse(readFileSync('app/src-tauri/tauri.conf.json', 'utf8'));
  if (tag && tag !== `v${version}`) {
    throw new Error(`expected tag v${version} to match tauri.conf.json, got ${tag}`);
  }
  const manifest = buildManifest({
    version,
    notes: latestNotes(readFileSync('CHANGELOG.md', 'utf8')),
    date: new Date().toISOString(),
    signatures: findSignatures(folder),
  });
  writeFileSync(join(folder, 'latest.json'), `${JSON.stringify(manifest, null, 2)}\n`);
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) main(...process.argv.slice(2));
