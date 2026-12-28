// Fiche d'une version, jointe à la release sous le nom version.json : même forme que l'API de GitHub, mais sans sa limite de 60 demandes par heure et par adresse IP.
// Le jour où les versions seront sur le serveur de NewLabs, ce fichier, servi par lui, suffit. usage : node tools/liste-version.mjs v3.7.1 out
import crypto from 'node:crypto'; import fs from 'node:fs'; import path from 'node:path';
const [v, d] = process.argv.slice(2); if (!/^v\d+\.\d+\.\d+$/.test(v ?? '') || !d) { console.error('Usage : node tools/liste-version.mjs v1.4.0 dossier'); process.exit(1); } const f = path.join(d, 'version.json'); fs.rmSync(f, { force: true });
const assets = fs.readdirSync(d).sort().map(name => { const b = fs.readFileSync(path.join(d, name)); return { name, state: 'uploaded', size: b.length, digest: 'sha256:' + crypto.createHash('sha256').update(b).digest('hex'), browser_download_url: `https://github.com/trikestv/NewLabs/releases/download/${v}/${name}` }; });
fs.writeFileSync(f, JSON.stringify({ tag_name: v, assets }, null, 1) + '\n'); console.log(fs.readFileSync(f, 'utf8'));
