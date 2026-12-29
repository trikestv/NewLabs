// Le son ne doit jamais rester muet sans le dire, ni gêner YouTube, Discord et les autres. Chaque panne a ici son remède ; la liste complète, avec son essai, est dans docs/SON.md.
import { avis, dort, host, joueur, natAppareils, natDispo, rendLaMain, prendLaMain, reveille, sortie, sortieVoulue } from '@newlabs/audio-engine'; import { isAudio } from '@newlabs/project-format'; import * as A from './store.ts'; import { choixSon, get, put, saveSettings, T, toast, useS } from './store.ts';

const repart = () => put({ son: get().son + 1 }), appareils = async () => (natDispo() ? await natAppareils().catch(() => null) : null);
/** Ce qui attend la fin de la prise ou de la lecture : on ne coupe jamais quelqu'un qui enregistre pour changer de carte. */
let attente: (() => void) | null = null; const libre = (f: () => void, lecture = false) => { const s = get(); if (s.recording || (lecture && s.playing)) attente = f; else f(); };
/** Relance le moteur sans perdre la place : la lecture reprend là où elle était, le micro se rouvre. */
export async function relance(reprend = true) {
  const s = get(), b = host.meter.b, joue = s.playing && !s.recording, mic = s.micOn; if (s.recording) await A.stopRec(); else if (joue) A.stopAll(); put({ micOn: false }); await host.rebranche(true).catch(() => {}); repart(); if (host.mode === 'off') return; if (mic) await A.micOpen(A.micro.seul); if (joue && reprend) { A.saute(b); await A.play(true); }
}

// ── Pannes de la carte son ──
let pannes = 0;
/** Une carte son débranchée ne doit pas laisser un studio muet : on reprend sur la sortie par défaut, puis sur le moteur compatible. */
host.onPanne = (m, micro) => {
  if (micro) { const r = get().recording, x = m || T('Le micro a été débranché.', 'The microphone was unplugged.'); put({ micOn: false, ecoute: false, micErr: x }); A.refreshMon(); if (r) void A.stopRec(); toast(r ? T('Le micro ne répond plus : la prise s’arrête là, et elle est gardée.', 'The microphone stopped responding: the take ends here, and it is kept.') : x, true); return; }
  toast(m, true); if (get().set.moteur === 'exclusif') saveSettings({ moteur: 'partage' }); if (get().playing) put({ playing: false }); const encore = host.mode === 'natif'; repart(); if (!encore) return;
  if (get().recording) void A.stopRec(); const c = choixSon(); host.choix = ++pannes > 2 || !c ? null : { ...c, sortie: '', exclusif: false }; setTimeout(() => (pannes = 0), 60000); void host.rebranche().catch(() => {}).finally(() => { repart(); put({ micOn: false, ecoute: false }); });
};
/** Le moteur « Rapide » est voulu, mais un autre joue à sa place parce que la carte était prise ou absente. */
export const enRepli = () => natDispo() && get().set.moteur !== 'web' && host.mode !== 'off' && !host.nat;
let essai = 0;
/** Remet la carte demandée dès qu'elle est libre ou rebranchée. `vite` : c'est la personne qui le demande. */
export async function retente(vite = false) {
  const c = choixSon(); if (!c || host.mode === 'off' || !(enRepli() || (host.nat && c.sortie && host.choix?.sortie !== c.sortie))) return; const n = Date.now(); if (!vite && n - essai < 15000) return; essai = n;
  if (host.nat && !vite) { const l = await appareils(); if (!l?.sorties.some(x => x.id === c.sortie)) return; }
  libre(async () => { host.choix = { ...c, exclusif: false }; const avant = host.nat?.infos.nom; await relance(); if (host.nat && host.nat.infos.nom !== avant) toast(T(`Ta carte son est revenue : le son sort par « ${host.nat.infos.nom} ».`, `Your sound card is back: sound now plays through “${host.nat.infos.nom}”.`)); else if (vite && !host.nat) toast(T('La carte son est toujours prise ou absente.', 'The sound card is still busy or missing.'), true); }, !vite);
}

// ── Nouvelles du moteur ──
let plantes: number[] = [];
host.onSigne = (k, micro) => {
  if (k === 'plante') { const n = Date.now(); plantes = [...plantes.filter(t => n - t < 60000), n]; if (plantes.length > 3) { if (get().playing) A.stopAll(); toast(T('Le moteur audio s’arrête sans cesse. Enlève le dernier effet ajouté, ou rouvre NewLabs : ton projet est enregistré.', 'The audio engine keeps stopping. Remove the last effect you added, or reopen NewLabs: your project is saved.'), true); return; } void relance().then(() => toast(T('Le moteur audio s’était arrêté : il est reparti.', 'The audio engine had stopped: it is running again.'))); }
  else if (k === 'change' && micro) { if (get().micOn) libre(() => void A.micOpen(A.micro.seul).then(ok => { if (ok) toast(T(`Micro : « ${host.inputNom} ».`, `Microphone: “${host.inputNom}”.`)); })); }
  else if (k === 'change') libre(() => void relance().then(() => { if (host.nat) toast(T(`Le son sort maintenant par « ${host.nat.infos.nom} ».`, `Sound now plays through “${host.nat.infos.nom}”.`)); }));
  else if (k === 'muet') toast(T('NewLabs est coupé dans le mélangeur de volume de Windows : tu n’entends rien.', 'NewLabs is muted in the Windows volume mixer: you cannot hear anything.'), true, { label: T('Remettre le son', 'Unmute'), fn: () => host.send(['@remet']) });
  else if (k === 'craque') { const n = Math.min(1024, get().set.trames * 2); if (n > get().set.trames) libre(() => { saveSettings({ trames: n }); host.choix = choixSon(); void relance().then(() => toast(T(`Le son craquait : les paquets passent à ${n} échantillons. Le retard augmente un peu, les craquements s’arrêtent.`, `Sound was crackling: the buffer is now ${n} samples. Slightly more delay, fewer crackles.`))); }); }
  else if (k === 'autremicro') toast(T(`Le micro choisi n’est pas branché : NewLabs écoute « ${host.inputNom || 'celui de l’appareil'} ».`, `The chosen microphone is not plugged in: NewLabs is using “${host.inputNom || 'the default one'}”.`), true);
  else if (k === 'micromuet') setTimeout(() => { const m = host.stream?.getAudioTracks()[0]; if (m?.muted && m.readyState === 'live') toast(MUET(), true); }, 600);
};
const MUET = () => T('Aucun son n’arrive de ton micro. Il est peut-être coupé : bouton du casque, touche du clavier ou réglages de l’ordinateur.', 'No sound is coming from your microphone. It may be muted: headset button, keyboard key or computer settings.');
/* Le système coupe parfois le son : appel, mise en veille, autre application. S'il ne revient pas tout seul, la lecture s'arrête proprement et repart au prochain geste. */
avis.coupe = c => { if (c !== host.ctx) return; void (async () => { if (await reveille(c, 1500)) return; const s = get(); if (!s.playing && !s.recording) return; if (s.recording) await A.stopRec(); else A.stopAll(); toast(s.recording ? T('Le son a été interrompu par l’appareil : la prise s’arrête là, et elle est gardée.', 'Sound was interrupted by the device: the take ends here, and it is kept.') : T('Le son a été interrompu par l’appareil. Appuie sur Lecture pour reprendre.', 'Sound was interrupted by the device. Press Play to resume.'), true); })(); };
if (typeof document !== 'undefined') for (const e of ['pointerdown', 'keydown'] as const) addEventListener(e, () => { const c = host.ctx; if (c && c.state !== 'running' && !dort(c)) void reveille(c, 1500); }, { capture: true, passive: true });
avis.sortie = () => toast(T('La sortie choisie n’est pas branchée : le son sort par celle de l’ordinateur.', 'The chosen output is not plugged in: sound plays through the computer’s own.'), true);

// ── Sorties et micros qu'on branche et débranche ──
/** Sortie du moteur du navigateur. Gardée, elle sert dès l'ouverture, et pour toutes les pages : studio, Écouter, platines, séparation. */
export async function choisitSortie(id: string) { if (await sortie(id)) saveSettings({ outId: id }); else toast(T('Cette sortie n’a pas pu être activée.', 'This output could not be enabled.'), true); }
async function branche() {
  if (natif2()) { void retente(); return; } const id = get().set.outId; if (!id || !navigator.mediaDevices?.enumerateDevices) return; const L = (await navigator.mediaDevices.enumerateDevices().catch(() => [])).filter(d => d.kind === 'audiooutput'); if (!L.some(d => d.deviceId)) return; const d = L.find(d => d.deviceId === id);
  if (!d && sortieVoulue()) { if (get().playing && !get().recording) A.stopAll(); await sortie(''); avis.sortie!(); } else if (d && !sortieVoulue() && (await sortie(id))) toast(T(`Le son sort de nouveau par « ${d.label || 'la sortie choisie'} ».`, `Sound plays through “${d.label || 'the chosen output'}” again.`));
}
const natif2 = () => natDispo() && get().set.moteur !== 'web';
let bt = 0; if (typeof navigator !== 'undefined') navigator.mediaDevices?.addEventListener?.('devicechange', () => { clearTimeout(bt); bt = window.setTimeout(() => void branche(), 700); }); if (typeof window !== 'undefined') addEventListener('focus', () => void retente());

// ── Micro ──
/** Un casque Bluetooth ne sait pas faire les deux : dès que son micro s'ouvre, tous les sons de l'ordinateur passent en qualité téléphone. */
export const sansFil = (nom: string) => /bluetooth|hands[- ]?free|mains[- ]libres|airpods|\bhfp\b/i.test(nom);
const dits = new Set<string>(); let inutile = 0, vide = 0, vuM = 0, ditVide = false;
const enVue = () => { const s = get(), t = s.project?.tracks.find(t => t.id === s.track); return s.page === 'studio' && s.panelOpen && (s.panel === 'rec' || s.panel === 'inst') && !document.hidden && !!t && isAudio(t.kind); };
/* Le micro ne reste ouvert que s'il sert : Discord retrouve un bon son, et le voyant du micro s'éteint. */
const range = () => { const s = get(); if (!s.micOn || s.recording) { inutile = 0; return; } if (s.page !== 'studio') { A.micClose(); return; } const b = sansFil(host.inputNom); if (s.ecoute || (enVue() && !(b && A.micro.seul))) { inutile = 0; return; } if (++inutile >= (b ? 5 : 30)) { inutile = 0; A.micClose(); } };
/* Une prise sans aucun son : mieux vaut le dire tout de suite qu'à la fin de la chanson. */
host.onMeter.add(m => { const n = performance.now(), d = Math.min(200, n - vuM); vuM = n; const s = get(); if (!s.recording || !s.micOn) { vide = 0; ditVide = false; return; } if (!m.roll || m.cin > 0 || Math.max(m.inl, m.inr) > 2e-5) { vide = 0; return; } vide += d; if (vide > 3000 && !ditVide) { ditVide = true; toast(MUET(), true); } });

// ── Chien de garde ── pendant la lecture, le moteur donne des nouvelles trente fois par seconde ; trois secondes de silence veulent dire qu'il est bloqué
let muet = 0, debut = 0; const garde = () => { range(); const s = get(), n = performance.now(); if (!s.playing || host.dehors || !host.marche || n - Math.max(host.dernier, debut) < 3000) { muet = 0; return; } if (++muet >= 2) { muet = 0; debut = n; host.onSigne?.('plante'); } };
useS.subscribe((s, o) => {
  if (s.playing !== o.playing) { debut = performance.now(); if (s.playing) prendLaMain('studio'); else rendLaMain('studio'); } if (attente && !s.recording && !s.playing) { const f = attente; attente = null; setTimeout(f, 60); }
  if (s.page !== o.page && s.micOn) range();
  if (s.micOn && !o.micOn) { const nom = host.inputNom, id = get().set.outId; if (sansFil(nom) && !dits.has(nom)) { dits.add(nom); toast(T('Micro sans fil : tant qu’il est ouvert, ton casque passe en qualité téléphone, même pour YouTube et Discord. NewLabs le referme dès la fin de la prise. Un micro à part ou un casque filaire évite ça.', 'Wireless mic: while it is open, your headset drops to phone quality, even for YouTube and Discord. NewLabs closes it as soon as the take ends. A separate mic or wired headphones avoid this.'), true); } /* la permission du micro donne aussi accès aux sorties */ if (id && !natif2() && sortieVoulue() !== id) void sortie(id); }
});
joueur('studio', () => { const s = get(); if (s.playing && !s.recording) A.stopAll(); if (host.mode !== 'off' && host.marche) host.send(['preview', -1, 0, 0]); });
if (typeof window !== 'undefined') setInterval(garde, 1000);

// ── Écran ── sur un téléphone, l'écran qui s'éteint coupe la prise : il reste allumé pendant l'enregistrement et la lecture du studio
let veille: { release: () => Promise<void> } | null = null, demande = false;
async function ecran() { const veut = (get().recording || (get().playing && get().page === 'studio')) && !document.hidden; if (!veut) { void veille?.release().catch(() => {}); veille = null; return; } if (veille || demande || !(navigator as any).wakeLock) return; demande = true; try { const v = await (navigator as any).wakeLock.request('screen'); v.addEventListener?.('release', () => { if (veille === v) veille = null; }); veille = v; } catch { /* batterie faible, ou refusé : tant pis */ } finally { demande = false; } if (!get().recording && !get().playing) void ecran(); }
useS.subscribe((s, o) => { if (s.recording !== o.recording || s.playing !== o.playing || s.page !== o.page) void ecran(); }); document.addEventListener('visibilitychange', () => void ecran());
