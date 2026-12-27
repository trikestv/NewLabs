// Banques de sons personnelles : des dossiers de l'ordinateur, dans l'application Windows seulement.
import { FolderOpen, FolderPlus, RefreshCw, Trash2 } from 'lucide-react'; import { INST } from '@newlabs/audio-engine';
import * as A from './store.ts'; import { get, put, useS, useT, type Dir, type Snd } from './store.ts';
export const desktop = () => !!window.__TAURI__;
const call = <T,>(cmd: string, a?: any): Promise<T> => window.__TAURI__.core.invoke(cmd, a), last = (p: string) => p.split(/[\\/]/).filter(Boolean).pop() ?? p, err = (e: any) => String(e?.message ?? e);
async function show(l: [string, boolean][], fresh = false) {
  const old = get().dirs; put({ dirs: l.map(([path, ok]) => (!fresh && old.find(d => d.path === path && d.ok === ok)) || { path, name: last(path), ok, busy: ok, files: [] }) });
  await Promise.all(get().dirs.filter(d => d.busy).map(async d => { let files: Snd[] = []; try { files = (await call<[string, number][]>('scan_sound_folder', { path: d.path })).map(([p, s]) => ({ d: d.path, p, n: last(p).replace(/\.[^.]+$/, ''), s })); } catch { d = { ...d, ok: false }; } put({ dirs: get().dirs.map(x => (x.path === d.path ? { ...d, files, busy: false } : x)) }); }));
}
export const loadDirs = async (fresh = false) => { if (!desktop()) return; try { await show(await call('sound_folders'), fresh); } catch (e) { A.toast(A.T('Banques de sons illisibles : ', 'Sound banks cannot be read: ') + err(e), true); } };
export const addDirs = async () => { const n = get().dirs.length; try { await show(await call('add_sound_folders')); const d = get().dirs.slice(n), k = d.reduce((s, x) => s + x.files.length, 0); if (d.length) A.toast(k ? A.T(`${k} sons ajoutés à ta banque.`, `${k} sounds added to your bank.`) : A.T('Aucun son lisible dans ce dossier.', 'No readable sound in this folder.'), !k); } catch (e) { A.toast(A.T('Ce dossier n’a pas pu être ajouté : ', 'This folder could not be added: ') + err(e), true); } };
const dropDir = async (path: string) => { try { await show(await call('remove_sound_folder', { path })); } catch (e) { A.toast(err(e), true); } };
export const readSnd = async (s: Snd) => { const b = await call<ArrayBuffer | number[]>('read_sound', { dir: s.d, path: s.p }); return b instanceof ArrayBuffer ? b : new Uint8Array(b).buffer; };
/** Pose un son sur la timeline : comme un fichier glissé depuis l'explorateur. */
export const addSnd = async (s: Snd, at?: number, tid?: number) => { try { await A.importFiles([new File([await readSnd(s)], last(s.p))], at, tid); } catch (e) { A.toast(A.T(`Impossible de lire ${last(s.p)} : `, `Cannot read ${last(s.p)}: `) + err(e), true); } };
export const sndKey = (s: Snd) => s.d + '\n' + s.p, findSnd = (k: string) => get().dirs.flatMap(d => d.files).find(s => sndKey(s) === k);
export async function padSnd(s: Snd, tid: number, pad: number) { try { await A.ownPad(tid, pad, s.n, await A.decode(await readSnd(s))); A.toast(A.T(`« ${s.n} » est sur le pad ${INST.pads[pad].fr}.`, `“${s.n}” is on the ${INST.pads[pad].en} pad.`)); } catch (e) { A.toast(A.T('Ce son est illisible : ', 'This sound cannot be read: ') + err(e), true); } }
export async function sampler(s: Snd) { try { const pcm = await A.decode(await readSnd(s)); await A.samplerTrack(s.n, pcm); } catch (e) { A.toast(err(e), true); } }

/** Dans les Paramètres : ajouter, actualiser et retirer des dossiers. */
export function FolderSettings() {
  const t = useT(), dirs = useS(s => s.dirs); if (!desktop()) return <><h2>{t('Mes banques de sons', 'My sound banks')}</h2><p>{t('L’application Windows peut ajouter tes propres dossiers de sons à la bibliothèque.', 'The Windows app can add your own sound folders to the library.')}</p><button className="btn sm gh" onClick={() => A.go('telechargement')}>{t('Voir l’application', 'See the app')}</button></>;
  return <><h2>{t('Mes banques de sons', 'My sound banks')}</h2><p>{t('Ajoute un ou plusieurs dossiers : leurs sons, sous-dossiers compris, apparaissent dans la bibliothèque. Les fichiers restent à leur place.', 'Add one or more folders: their sounds, subfolders included, show up in the library. The files stay where they are.')}</p>
    {dirs.length > 0 && <ul className="dirs">{dirs.map(d => <li key={d.path}><FolderOpen size={18} /><div><strong>{d.name}</strong><span title={d.path}>{d.path}</span></div><span className={d.ok ? 'dim' : 'warn'}>{d.busy ? t('Lecture…', 'Reading…') : d.ok ? t(`${d.files.length} sons`, `${d.files.length} sounds`) : t('Introuvable', 'Not found')}</span><button className="ib" aria-label={t('Retirer ', 'Remove ') + d.name} title={t('Retirer de la bibliothèque (les fichiers ne sont pas supprimés)', 'Remove from the library (files are not deleted)')} onClick={() => dropDir(d.path)}><Trash2 size={16} /></button></li>)}</ul>}
    <div className="rowb"><button className="btn sm" onClick={addDirs}><FolderPlus size={16} />{t('Ajouter des dossiers', 'Add folders')}</button>{dirs.length > 0 && <button className="btn sm gh" onClick={() => loadDirs(true)}><RefreshCw size={15} />{t('Actualiser', 'Refresh')}</button>}</div></>;
}
