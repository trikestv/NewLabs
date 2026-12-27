// Change la version partout : `node tools/version.mjs 1.4.0`
// `node tools/version.mjs --libre` : prend la version actuelle ou, si son tag existe déjà, la suivante qui est libre (1.3.0 → 1.3.1).
import { execFileSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';
const racine = new URL('../', import.meta.url), D = 'apps/desktop/', T = D + 'src-tauri/';
const lire = f => readFileSync(new URL(f, racine), 'utf8');
let v = process.argv[2];
if (v === '--libre') {
  const pris = new Set(execFileSync('git', ['tag', '--list'], { cwd: racine, encoding: 'utf8' }).split(/\s+/));
  v = JSON.parse(lire('package.json')).version;
  while (pris.has('v' + v)) v = v.replace(/\d+$/, n => +n + 1);
}
if (!/^\d+\.\d+\.\d+$/.test(v ?? '')) { console.error('Usage : node tools/version.mjs 1.4.0 | --libre'); process.exit(1); }
const N = '\\d+\\.\\d+\\.\\d+', json = [new RegExp(`("version": ?")${N}`), `$1${v}`];
const changer = (f, ...regles) => { let s = lire(f); for (const [re, par] of regles) { if (!re.test(s)) throw new Error('Version introuvable dans ' + f); re.lastIndex = 0; s = s.replace(re, par); } writeFileSync(new URL(f, racine), s); };
for (const f of ['package.json', 'apps/web/package.json', 'apps/server/package.json', D + 'package.json', T + 'tauri.conf.json']) changer(f, json);
changer('packages/plugin/Cargo.toml', [new RegExp(`^(version = ")${N}`, 'm'), `$1${v}`]); changer('packages/plugin/Cargo.lock', [new RegExp(`(name = "newlabs-plugin"\\r?\\nversion = ")${N}`), `$1${v}`]);
changer(T + 'Cargo.toml', [new RegExp(`^(version = ")${N}`, 'm'), `$1${v}`]);
changer(T + 'Cargo.lock', [new RegExp(`(name = "newlabs[^"]*"\\r?\\nversion = ")${N}`), `$1${v}`]);
changer(D + 'installer.nsi', [new RegExp(`(VIProductVersion ")${N}`), `$1${v}`], [new RegExp(`("(?:FileVersion|DisplayVersion)" ")${N}`, 'g'), `$1${v}`]);
console.log(v);
