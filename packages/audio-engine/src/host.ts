// Moteur côté navigateur : contexte audio, échantillons, enregistrement, mesures et rendu hors ligne.
import { NLCore } from './core.js';
import coreSrc from './core.js?raw';
import tailSrc from './worklet-tail.js?raw';
import wasmB64 from './dsp.wasm?b64';
import { projectEnd, usedSamples, type Pcm, type Project, type Track } from '@newlabs/project-format';
import { Syncer, VIF, type FxDef, type InstCat } from './sync.ts'; import { bankReady, failed, loadBank } from './banks.ts'; import { avis, chaqueTour, contexte, dort, REPOS, reveille, session } from './contextes.ts'; import { natAvance, natDispo, Natif, natRendu, type NatChoix } from './natif.ts';

export const wasmBytes: Uint8Array = Uint8Array.from(atob(wasmB64), c => c.charCodeAt(0));
export type RecChunk = { t: 'rec'; b: number; wrap: boolean; l: Float32Array; r: Float32Array | null };
export type Meter = { b: number; roll: number; cin: number; tracks: Map<number, [number, number]>; m: number; s: number; i: number; tp: number; pa: number; pb: number; inl: number; inr: number; hz: number; conf: number; sp: Float32Array; load: number };
const nullMeter: Meter = { b: 0, roll: 0, cin: 0, tracks: new Map(), m: -70, s: -70, i: -70, tp: -90, pa: 0, pb: 0, inl: 0, inr: 0, hz: 0, conf: 0, sp: new Float32Array(1024).fill(-120), load: 0 };
export const parseStats = (d: any): Meter => { const a: Float32Array = d.m, n = (a.length - 10) / 3, tracks = new Map<number, [number, number]>(); for (let i = 0; i < n; i++) tracks.set(a[i * 3], [a[i * 3 + 1], a[i * 3 + 2]]); const z = a.subarray(n * 3); return { b: d.b, roll: d.roll, cin: d.cin, tracks, m: z[0], s: z[1], i: z[2], tp: z[3], pa: z[4], pb: z[5], inl: z[6], inr: z[7], hz: z[8], conf: z[9], sp: d.sp, load: d.load ?? 0 }; };

/* Avant Chrome 115 (encore courant dans les applications Android), un moteur de cette taille ne peut pas être préparé d'un coup sur le fil principal : là, on en garde quelques-uns prêts d'avance. */
const mod = await WebAssembly.compile(wasmBytes as BufferSource), prets: WebAssembly.Instance[] = []; let direct = true, enCours = false; try { prets.push(new WebAssembly.Instance(mod, {})); } catch { direct = false; }
const remplit = async () => { if (direct || enCours) return; enCours = true; try { while (prets.length < 12) prets.push(await WebAssembly.instantiate(mod, {})); } finally { enCours = false; } };
const neuf = (): WebAssembly.Instance | WebAssembly.Module => { const i = prets.pop(); void remplit(); if (!i && !direct) throw new Error('Le moteur se prépare. Réessaie dans un instant.'); return i ?? mod; };
await remplit(); const probe = new NLCore(neuf(), 48000);
export const FX: FxDef[] = probe.json('fx_catalog');
export const INST: InstCat = probe.json('inst_catalog'); for (const x of [...INST.patches, ...INST.kits]) x.fr = x.fr.replace(/'/g, '’');
/** Fiche commune à tous les plugins VST3 : ils portent leurs propres réglages. */
export const VST3: FxDef = { id: 'vst3', cat: 'vst', fr: 'Plugin VST3', en: 'VST3 plugin', mix: 100, ps: [] };
/** Effets trop lents pour s'entendre en chantant, et qui ne changent pas la voix : laissés de côté en direct, gardés sur la prise. */
export const LENTS = ['denoise'];
export const fxDef = (id: string) => (id === 'vst3' ? VST3 : FX.find(d => d.id === id));
export const aPlugin = (p: Project) => [...p.tracks, p.master].some(t => t.vsti || t.fx.some(f => f.id === 'vst3' && f.vst));

export class AudioHost {
  ctx: AudioContext | null = null; node: AudioWorkletNode | null = null; sp: ScriptProcessorNode | null = null; core: any = null; mode: 'off' | 'worklet' | 'script' | 'natif' = 'off';
  /** Application Windows : moteur natif voulu, ou `null` pour celui du navigateur. */ choix: NatChoix | null = null; nat: Natif | null = null; /** La carte son a lâché, ou n'a pas pu s'ouvrir : message à montrer. */ onPanne: ((m: string, micro: boolean) => void) | null = null; /** Autres nouvelles du son : moteur planté, sortie ou micro de Windows changés, NewLabs coupé dans le mélangeur, carte qui manque de son, micro choisi absent, micro sans son. */ onSigne: ((k: 'plante' | 'change' | 'muet' | 'craque' | 'autremicro' | 'micromuet', micro?: boolean) => void) | null = null; private perdue: Natif | null = null;
  pcm = new Map<string, Pcm>(); private nums = new Map<string, number>(); private loaded = new Set<string>(); private free = 1; private sync: Syncer | null = null; private proj: Project | null = null; private monId = -1;
  meter: Meter = nullMeter; onMeter = new Set<(m: Meter) => void>(); onRec: ((c: RecChunk) => void) | null = null; private recEnd: (() => void) | null = null; private asks = new Map<number, (v: any) => void>(); private askId = 0; private starting: Promise<void> | null = null;
  stream: MediaStream | null = null; private src: MediaStreamAudioSourceNode | null = null; inputCh = 1; inputInfo: MediaTrackSettings | null = null;
  get sr() { return this.nat?.infos.sr ?? this.ctx?.sampleRate ?? this.srDehors; }
  num = (id: string) => { let n = this.nums.get(id); if (n === undefined) { n = this.free++; this.nums.set(id, n); } return n; };
  /** Ouvre le moteur et le met en marche. `marche` dit ensuite si le son sort vraiment. */
  async start(): Promise<void> { if (this.dehors) return; await this.file.catch(() => {}); await this.amorce(); this.debout(); await this.anime(); }
  /** Prépare le moteur sans attendre qu'il joue. */
  amorce(): Promise<void> { return (this.starting ??= this.boot().catch(e => { this.starting = null; throw e; })); } private anime = async () => { if (this.ctx && this.ctx.state !== 'running') await reveille(this.ctx); };
  get marche() { return !!this.dehors || !!this.nat || this.ctx?.state === 'running'; }
  // ── Repos ── plus rien ne joue depuis une minute : la carte s'arrête, et repart au premier ordre
  private vu = 0; private calme = 0; private somme = false; /** dernier signe de vie du moteur */ dernier = 0;
  private actif = () => Date.now() - this.vu < 5000 || !!this.meter.roll || this.meter.cin > 0 || !!this.stream || this.micOuvert || /* une note tenue, une réverbe qui traîne */ [...this.meter.tracks.values()].some(v => Math.max(v[0], v[1]) > 1e-4);
  private debout() { this.vu = Date.now(); if (this.nat && this.somme) { this.somme = false; this.nat.veille(false); } else if (this.ctx && this.ctx.state !== 'running' && dort(this.ctx)) void reveille(this.ctx); }
  private guette = false; private guet() { if (this.guette) return; this.guette = true; chaqueTour(n => { if (!this.nat || this.somme || this.actif()) { this.calme = n; return; } if (n - this.calme >= REPOS) { this.somme = true; this.nat.veille(true); } }); }
  /** Change de moteur ou de carte son : tout repart, et le projet est renvoyé en entier. Les demandes passent l'une après l'autre : jamais deux moteurs ouverts. `muette` : sans message si la carte refuse. */
  rebranche(muette = false): Promise<void> { return (this.file = this.file.catch(() => {}).then(() => { this.muette = muette; return this.refait(); }).finally(() => { this.muette = false; })); } private file: Promise<void> = Promise.resolve(); private muette = false;
  private async refait() { await this.starting?.catch(() => {}); const p = this.proj ?? this.sync?.prev ?? null, b = this.meter.b, on = this.mode !== 'off'; this.closeInput(); await this.nat?.ferme(); this.nat = null; this.node?.disconnect(); this.sp?.disconnect(); this.node = this.sp = this.core = null; await this.ctx?.close().catch(() => {}); this.ctx = null; this.mode = 'off'; this.sync = null; this.starting = null; this.loaded.clear(); this.bnum.clear(); this.bids = 0; this.pushing.clear(); this.meter = nullMeter; this.proj = p; this.somme = false; if (on) { await this.amorce(); await this.anime(); this.send(['seek', b]); } }
  private async boot() {
    if (this.choix) { /* carte absente ou mode refusé : la même sans exclusif, puis la sortie de Windows, puis seulement le moteur du navigateur */ const v = this.choix, L = [v, { ...v, exclusif: false }, { ...v, exclusif: false, sortie: '' }].filter((c, i, T) => T.findIndex(x => x.exclusif === c.exclusif && x.sortie === c.sortie) === i); let dit = false; for (const c of L) { try { this.nat = await Natif.ouvre(c, d => this.recv(d)); this.choix = c; this.mode = 'natif'; this.calme = Date.now(); this.guet(); this.pret(); return; } catch (e: any) { this.nat = null; if (!dit && !this.muette) { dit = true; this.onPanne?.(String(e?.message ?? e), false); } } } this.choix = null; }
    const ctx = (this.ctx = contexte({ latencyHint: 'interactive' }, this.actif)); const recv = (e: { data: any }) => this.recv(e.data);
    const make = () => { const n = new AudioWorkletNode(ctx, 'newlabs', { numberOfInputs: 1, numberOfOutputs: 1, outputChannelCount: [2], channelCount: 2, channelCountMode: 'max', processorOptions: { bytes: wasmBytes } }); n.port.onmessage = recv; /* une erreur dans le moteur le rendrait muet pour toujours : la page le relance */ n.onprocessorerror = () => this.onSigne?.('plante'); n.connect(ctx.destination); this.node = n; this.mode = 'worklet'; };
    const code = coreSrc.replace('export class', 'class') + '\n' + tailSrc, W = ctx.audioWorklet, pose = (u: string) => { const p = W.addModule(u); p.catch(() => {}); return p; };
    if (W) try { /* Le fichier du site, sinon la copie déjà dans la page. Un réseau qui ne répond plus ne donne pas d'erreur : sans limite de temps, le studio resterait muet sans rien dire. */
      const a = pose(new URL('nl-worklet.js', document.baseURI).href), lent = new Promise<never>((_, non) => setTimeout(non, 3000));
      await Promise.race([a, lent]).catch(() => Promise.any([a, pose(URL.createObjectURL(new Blob([code], { type: 'text/javascript' })))])); make();
    } catch { /* secours juste après */ }
    if (this.mode === 'off') { // secours : traitement sur le thread principal
      const core = (this.core = new NLCore(neuf(), ctx.sampleRate)); core.cmd(['set_repos', 1]); const n = (this.sp = ctx.createScriptProcessor(2048, 2, 2)); let k = 0, t = 0, f = 0, load = 0; n.onaudioprocess = e => { const a = performance.now(), L = e.outputBuffer.length, i0 = e.inputBuffer.getChannelData(0), i1 = e.inputBuffer.getChannelData(1), o0 = e.outputBuffer.getChannelData(0), o1 = e.outputBuffer.getChannelData(1); for (let p = 0; p < L; p += 128) core.step(i0.subarray(p, p + 128), i1.subarray(p, p + 128), o0.subarray(p, p + 128), o1.subarray(p, p + 128), (d: any) => this.recv(d)); k += L; f += L; t += performance.now() - a; if (f > ctx.sampleRate) { load = t / ((f / ctx.sampleRate) * 1000); t = f = 0; } if (k > ctx.sampleRate / 30) { k = 0; const s = core.stats() as any; s.load = load; this.recv(s); } }; n.connect(ctx.destination); this.mode = 'script'; }
    this.pret();
  }
  /** Plugins ouverts, tenus par `plugins.ts` : le numéro d'un plugin en direct, et de quoi en ouvrir une copie pour un export. */
  vst: (k: string) => number = () => 0; vstCopie: ((p: Project, sr: number) => Promise<{ num: (k: string) => number; fin: () => void }>) | null = null; onPret: (() => void) | null = null;
  plugins() { this.sync?.plugins(); if (this.monId >= 0 && this.sync && this.proj) this.pousse(this.proj); } place(tid: number, uid: string) { if (this.dehors) return this.proj?.tracks.find(t => t.id === tid)?.fx.findIndex(f => f.uid === uid) ?? -1; return this.sync?.place(tid, uid) ?? -1; }
  private pret() { this.onPret?.(); this.monVu = -1; this.pousse_ = this.vif = null; this.sync = new Syncer(this.send, FX, INST, this.num, false, this.bank, k => (this.nat ? this.vst(k) : 0)); if (this.proj) { const p = this.proj; this.proj = null; this.apply(p); } }
  private recv(d: any) { if (d.t === 'm') { this.dernier = performance.now(); this.meter = parseStats(d); if (this.fige !== null) this.meter.b = this.fige; else if (this.visee !== null) this.meter.b = this.visee; /* la voix en direct se voit sur le niveau de sa piste */ const v = this.meter.tracks.get(VIF); if (v) { this.meter.tracks.delete(VIF); const m = this.vif && this.meter.tracks.get(this.vif.t.id); if (m) this.meter.tracks.set(this.vif!.t.id, [Math.max(m[0], v[0]), Math.max(m[1], v[1])]); } this.onMeter.forEach(f => f(this.meter)); } else if (d.t === 'rec') this.onRec?.(d); else if (d.t === 'recend') { this.recEnd?.(); this.recEnd = null; } else if (d.t === 'ans') { this.asks.get(d.id)?.(d.v); this.asks.delete(d.id); } else if (d.t === 'perdu') { /* une panne se dit une fois, même si la carte la répète */ if (this.nat && this.perdue === this.nat) return; this.perdue = this.nat; this.onPanne?.(d.m, false); } else if (d.t === 'change' || d.t === 'muet' || d.t === 'craque') this.onSigne?.(d.t, !!d.micro); else if (d.t === 'microperdu') { this.micOuvert = false; this.onPanne?.(d.m, true); } }
  /** Dans le plugin, le son est ailleurs : le projet part par là, et le moteur de la page ne démarre jamais. */
  dehors: ((p: Project) => void) | null = null;
  srDehors = 48000;
  /** Des mesures venues d'un autre moteur que celui de la page. */
  mesure(m: Partial<Meter>) { this.meter = { ...this.meter, ...m }; this.onMeter.forEach(f => f(this.meter)); }
  /** Position demandée que le moteur n'a pas encore confirmée : les mesures parties avant, encore en route, ne font pas reculer la barre. */
  /** Position montrée pendant que le moteur avance ailleurs (calibration de la voix). */ fige: number | null = null;
  private visee: number | null = null; private viseeN = 0;
  send = (a: any[]) => { if (this.dehors) return; this.debout(); if (a[0] === 'seek' && (this.nat || this.node)) { const n = ++this.viseeN; this.visee = a[1]; queueMicrotask(() => void this.ask(['latency']).then(() => { if (n === this.viseeN) this.visee = null; })); } if (this.nat) this.nat.envoie(a); else if (this.node) this.node.port.postMessage(a); else if (this.core) { if (a[0] === '@stoprec') { this.core.flush((d: any) => this.recv(d)); this.core.cmd(['@rec', 0]); this.recv({ t: 'recend' }); } else this.core.cmd(a); } };
  ask(a: any[]): Promise<any> { if (this.core) return Promise.resolve(this.core.cmd(a)); if (!this.node && !this.nat) return Promise.resolve(0); const id = ++this.askId; return new Promise(r => { this.asks.set(id, r); this.send(['@ask', id, a]); setTimeout(() => { if (this.asks.delete(id)) r(0); }, 1500); }); }
  addPcm(id: string, p: Pcm) { this.pcm.set(id, p); }
  private ensure(p: Project) { for (const id of usedSamples(p)) this.load(id); }
  load(id: string) { const s = this.pcm.get(id); if (!s || this.loaded.has(id) || this.mode === 'off') return; this.loaded.add(id); this.send(['@smp', this.num(id), s.sr, s.ch]); }
  apply(p: Project) { if (this.dehors) { this.proj = p; this.dehors(p); return; } if (this.proj === p && this.pousse_ === p) return; this.proj = p; if (!this.sync) { for (const n of banksOf(p)) void loadBank(n); return; } this.ensure(p); this.pousse(p); }
  // ── S'entendre en direct ──
  // La voix du micro passe par une copie de la piste, avec ses effets, son volume et ses envois. Cette copie n'attend ni les autres pistes ni le master : elle sort tout de suite.
  // Un plugin VST3 ne peut pas être dédoublé : s'il y en a un, c'est la vraie piste qui reçoit le micro, avec tout son retard.
  private monGain = 0; private monVu = -1; private pousse_: Project | null = null; private vif: { t: Track; gain: number; d: Track } | null = null; private foc: [number, string | null] | null = null;
  private pousse(p: Project) {
    const t = this.monId < 0 ? undefined : p.tracks.find(x => x.id === this.monId), vst = !!this.nat && !!t?.fx.some(f => f.on && f.id === 'vst3' && this.vst(f.uid)), avant = this.vif; let q = p;
    if (t && !vst) { if (this.vif?.t !== t || this.vif.gain !== this.monGain) this.vif = { t, gain: this.monGain, d: { ...t, id: VIF, vol: Math.min(24, t.vol + this.monGain), solo: false, clips: [], frozen: undefined, fx: t.fx.filter(f => f.on && f.id !== 'vst3' && !LENTS.includes(f.id)).map(f => ({ ...f, uid: f.uid + '~' })), autos: t.autos.map(a => (a.fx ? { ...a, fx: a.fx + '~' } : a)) } }; q = { ...p, tracks: [...p.tracks, this.vif.d] }; } else this.vif = null;
    const m = vst ? t!.id : -1, o = this.monVu; this.monVu = m; this.pousse_ = p; this.sync!.apply(q, m, o); if (this.foc && this.vif?.d !== avant?.d) this.focus(...this.foc);
  }
  /** `id` : la piste où l'on s'entend, ou -1. `gain` : volume de sa propre voix, en dB, en plus de celui de la piste. */
  setMonitor(id: number, gain = this.monGain) { if (this.monId === id && this.monGain === gain) return; this.monId = id; this.monGain = gain; if (this.sync && this.proj) this.pousse(this.proj); }
  /** L'effet que la page dessine. Quand on s'entend en direct, c'est la voix du micro qui est montrée. */
  focus(tid: number, uid: string | null) { this.foc = [tid, uid]; const v = uid && this.vif?.t.id === tid ? this.sync?.place(VIF, uid + '~') ?? -1 : -1; this.send(v >= 0 ? ['focus', VIF, v] : ['focus', tid, uid ? this.place(tid, uid) : -1]); }
  /** Retard entre la bouche et le casque, en ms : la carte son d'un côté, les effets de l'autre. `complet` : tout le trajet du morceau, à cause d'un plugin VST3. */
  async retard() { const e = this.monId < 0 ? 0 : await this.ask(this.vif ? ['track_lat', VIF] : ['latency']); return { carte: this.estLatency() * 1000, effets: ((e || 0) / this.sr) * 1000, complet: this.monId >= 0 && !this.vif }; }
  private bnum = new Map<string, number>(); private bids = 0; private pushing = new Set<string>();
  /** Numéro de la banque dans le moteur en direct ; déclenche son chargement si elle manque. */
  private bank = (n: string) => { const k = this.bnum.get(n); if (k) return { num: k, zones: bankReady(n)!.zones }; void this.push(n); return null; };
  /** Envoie une banque par morceaux de 1 Mo, pour que la lecture en cours ne craque pas. */
  private async push(n: string) { if (this.pushing.has(n)) return; this.pushing.add(n); const b = await loadBank(n); if (b) { const k = ++this.bids, S = 1 << 19; this.send(['@bank', k, b.ch, b.sr, b.d.length]); for (let i = 0, c = 0; i < b.d.length; i += S) { this.send(['@bankd', k, i, b.d.slice(i, i + S)]); if (++c % 4 === 0) await new Promise(r => setTimeout(r, 0)); } this.bnum.set(n, k); this.sync?.arrived(n); } this.pushing.delete(n); }
  /** Attend que les instruments d'un projet soient dans le moteur, au plus `ms`. Répond tout de suite s'ils y sont déjà ou si leur téléchargement a échoué. */
  async ready(p: Project, ms = 10000) { const miss = () => [...banksOf(p)].some(n => !this.bnum.has(n) && !failed.has(n)), t0 = performance.now(); while (this.sync && miss() && performance.now() - t0 < ms) await new Promise(r => setTimeout(r, 20)); }
  /** Repart d'un moteur vide (changement de projet). */
  reset() { this.send(['stop']); this.send(['panic_all']); const o = this.sync?.prev; o?.tracks.forEach(t => this.send(['track_del', t.id])); if (o) for (let i = o.master.fx.filter(f => fxDef(f.id)).length - 1; i >= 0; i--) this.send(['fx_remove', 0, i]); if (this.sync) this.sync = new Syncer(this.send, FX, INST, this.num, false, this.bank, k => (this.nat ? this.vst(k) : 0)); this.monVu = -1; this.pousse_ = this.vif = null; this.send(['seek', 0]); this.proj = null; }

  // ── Entrée micro ──
  async openInput(o: { deviceId?: string; stereo?: boolean; raw?: boolean }) {
    this.closeInput(); const k = ++this.demande, raw = o.raw !== false, M = navigator.mediaDevices, prend = (id?: string) => M.getUserMedia({ audio: { deviceId: id ? { exact: id } : undefined, echoCancellation: !raw, noiseSuppression: !raw, autoGainControl: !raw, channelCount: { ideal: o.stereo ? 2 : 1 } } });
    /* Dans un navigateur, la question « autoriser le micro ? » arrive dès le clic, sans attendre que le moteur démarre. */ const web = !this.nat && !this.choix; if (web && !M?.getUserMedia) throw new DOMException('no mic', 'NotFoundError'); if (web) session('play-and-record'); const tot = web ? prend(o.deviceId) : null; tot?.catch(() => {});
    /* un micro choisi qui n'est plus là sera cherché autrement plus bas ; tout autre refus se dit tout de suite */ const part = this.start(); part.catch(() => {}); if (tot) try { await tot; } catch (e: any) { if (!o.deviceId || !['OverconstrainedError', 'NotFoundError'].includes(e?.name)) { session('auto'); throw e; } }
    try { await part; } catch (e) { void tot?.then(s => s.getTracks().forEach(t => t.stop()), () => {}); throw e; } if (this.nat) { try { const n = this.nat, r = await n.entree(this.choix?.entree ?? ''); if (k !== this.demande) { void n.entree(null).catch(() => {}); throw new DOMException('remplacé', 'AbortError'); } this.micOuvert = true; this.inputInfo = { deviceId: r.nom }; this.inputNom = r.nom; } catch (e: any) { throw e instanceof DOMException ? e : new DOMException(String(e?.message ?? e), 'OperationError'); } this.inputCh = o.stereo ? 2 : 1; this.send(['@mono', o.stereo ? 0 : 1]); return; }
    if (!M?.getUserMedia) throw new DOMException('no mic', 'NotFoundError'); let s: MediaStream, autre = false;
    session('play-and-record'); try { s = await (tot ?? prend(o.deviceId)); } catch (e: any) { /* le micro choisi n'est plus là : celui du système */ if (!o.deviceId || !['OverconstrainedError', 'NotFoundError'].includes(e?.name)) { session('auto'); throw e; } s = await prend(); autre = true; }
    if (k !== this.demande) { s.getTracks().forEach(t => t.stop()); throw new DOMException('remplacé', 'AbortError'); } this.stream = s; const m = s.getAudioTracks()[0]; this.inputInfo = m?.getSettings() ?? null; this.inputNom = m?.label ?? ''; this.inputCh = o.stereo ? 2 : 1; this.send(['@mono', o.stereo ? 0 : 1]);
    /* sans cela, un branchement refusé laisserait le micro allumé pour rien */ try { this.src = this.ctx!.createMediaStreamSource(s); this.src.connect((this.node ?? this.sp)!); } catch (e) { this.closeInput(); throw e; }
    m?.addEventListener('ended', () => { if (this.stream === s) { this.closeInput(); this.onPanne?.('', true); } }); m?.addEventListener('mute', () => { if (this.stream === s) this.onSigne?.('micromuet'); }); if (autre) this.onSigne?.('autremicro');
  }
  private micOuvert = false; private demande = 0; /** nom du micro ouvert, tel que l'appareil le donne */ inputNom = '';
  closeInput() { this.demande++; if (this.stream) session('auto'); this.inputNom = ''; if (this.nat && this.micOuvert) { this.micOuvert = false; void this.nat.entree(null).catch(() => {}); } this.src?.disconnect(); this.src = null; this.stream?.getTracks().forEach(t => t.stop()); this.stream = null; this.inputInfo = null; }
  /** Latence estimée par le navigateur, en secondes (entrée + sortie). */
  estLatency() { if (this.nat) return this.nat.infos.sortie / 1000 + this.nat.micro; const c = this.ctx as any; if (!c) return 0; const inp = (this.inputInfo as any)?.latency ?? 0.01; return (c.baseLatency || 0) + (c.outputLatency || 0) + inp + (this.mode === 'script' ? 4096 / this.sr : 0); }
  startRec(stereo: boolean) { this.send(['@rec', 1, stereo ? 1 : 0]); }
  stopRec(): Promise<void> { return new Promise(r => { this.recEnd = r; this.send(['@stoprec']); setTimeout(r, 1500); }); }
  async calibrate(): Promise<number | null> { this.send(['calib_start']); await new Promise(r => setTimeout(r, 3400)); for (let i = 0; i < 20 && !(await this.ask(['calib_done'])); i++) await new Promise(r => setTimeout(r, 100)); const v = await this.ask(['calib_result']); return v < 0 ? null : v / this.sr; }
}
export const host = new AudioHost();

/** Banques de sons réels utilisées par un projet. */
export const banksOf = (p: Project) => new Set(p.tracks.map(t => (t.synth ? INST.patches[t.synth.patch]?.bank : t.drums ? INST.kits[t.drums.kit]?.bank : '') || '').filter(Boolean));

/** Moteur hors ligne : même code DSP que la lecture, donc même son. */
export class Offline {
  core: any; private nums = new Map<string, number>(); private free = 1;
  constructor(public sr: number) { this.core = new NLCore(neuf(), sr); }
  num = (id: string) => { let n = this.nums.get(id); if (n === undefined) { n = this.free++; this.nums.set(id, n); } return n; };
  put(id: string, p: Pcm) { const n = this.num(id); this.core.cmd(['@smp', n, p.sr, p.ch]); return n; }
  get(n: number, sr = this.sr): Pcm { return { sr, ch: this.core.sample(n) }; }
}
const tick = () => new Promise<void>(r => setTimeout(r, 0));
/** Un projet avec des plugins se rend dans le moteur natif, avec une copie de chacun : la lecture en cours n'est pas dérangée. */
async function rendNatif(p: Project, o: { sr?: number; from?: number; to?: number; tail?: number; onProgress?: (x: number) => void }): Promise<{ pcm: Pcm; lufs: number; tp: number }> {
  const sr = o.sr ?? host.sr, q: any[][] = [], ids = new Map<string, number>(), num = (id: string) => { let n = ids.get(id); if (n === undefined) { n = ids.size + 1; ids.set(id, n); } return n; }; for (const id of usedSamples(p)) { const s = host.pcm.get(id); if (s) q.push(['@smp', num(id), s.sr, s.ch]); }
  await Promise.all([...banksOf(p)].map(loadBank)); const bn = new Map<string, number>(), c = await host.vstCopie!(p, sr); const t = setInterval(() => void natAvance().then(x => o.onProgress?.(x)).catch(() => {}), 200);
  try { new Syncer(a => q.push(a), FX, INST, num, true, n => { const b = bankReady(n); if (!b) return null; let k = bn.get(n); if (k === undefined) { k = bn.size + 1; bn.set(n, k); q.push(['@bank', k, b.ch, b.sr, b.d]); } return { num: k, zones: b.zones }; }, c.num).apply(p); const from = o.from ?? 0, to = o.to ?? projectEnd(p), r = await natRendu(q, sr, from, Math.ceil((((to - from) * 60) / p.bpm + (o.tail ?? 0)) * sr)); o.onProgress?.(1); return { pcm: { sr, ch: [r.l, r.r] }, lufs: r.lufs, tp: r.tp }; } finally { clearInterval(t); c.fin(); }
}
export async function renderProject(p: Project, o: { sr?: number; from?: number; to?: number; tail?: number; onProgress?: (x: number) => void; signal?: { stop: boolean } } = {}): Promise<{ pcm: Pcm; lufs: number; tp: number }> {
  if (natDispo() && host.vstCopie && aPlugin(p)) return rendNatif(p, o);
  const sr = o.sr ?? host.sr, e = new Offline(sr), c = e.core; for (const id of usedSamples(p)) { const s = host.pcm.get(id); if (s) e.put(id, s); }
  await Promise.all([...banksOf(p)].map(loadBank)); const bn = new Map<string, number>(); new Syncer(a => c.cmd(a), FX, INST, e.num, true, n => { const b = bankReady(n); if (!b) return null; let k = bn.get(n); if (k === undefined) { k = bn.size + 1; bn.set(n, k); c.cmd(['@bank', k, b.ch, b.sr, b.d.length]); c.cmd(['@bankd', k, 0, b.d]); } return { num: k, zones: b.zones }; }).apply(p); c.x.snap(); const from = o.from ?? 0, to = o.to ?? projectEnd(p), lat = c.x.latency(), n = Math.ceil((((to - from) * 60) / p.bpm + (o.tail ?? 0)) * sr); c.x.seek(from); c.x.play(0);
  const L = new Float32Array(n), R = new Float32Array(n), a = new Float32Array(128), b = new Float32Array(128); let t0 = performance.now(); for (let q = -lat; q < n; q += 128) { c.step(null, null, a, b, () => {}); if (q + 128 > 0) { const s = Math.max(0, -q), m = Math.min(128, n - q); L.set(a.subarray(s, m), Math.max(0, q)); R.set(b.subarray(s, m), Math.max(0, q)); } if (performance.now() - t0 > 40) { o.onProgress?.(Math.max(0, q / n)); await tick(); if (o.signal?.stop) throw new Error('annulé'); t0 = performance.now(); } }
  o.onProgress?.(1); return { pcm: { sr, ch: [L, R] }, lufs: c.x.lufs_int(), tp: c.x.true_peak() };
}
export const analyze = {
  bpmKey(p: Pcm) { const e = new Offline(p.sr), m = Math.min(p.ch[0].length, p.sr * 90), n = e.put('a', { sr: p.sr, ch: p.ch.map(c => c.subarray(0, m)) }); return { bpm: e.core.x.an_bpm(n) as number, key: e.core.x.an_key(n) as number }; },
  /** Note jouée par un son court (numéro MIDI, avec ses centièmes), ou -1 s'il n'en a pas de claire. */
  note(p: Pcm): number { const e = new Offline(p.sr), m = Math.min(p.ch[0].length, p.sr * 4); return e.core.x.an_note(e.put('a', { sr: p.sr, ch: p.ch.map(c => c.subarray(0, m)) })); },
  /** Tempo et position de chaque temps, en secondes. */
  beats(p: Pcm): { bpm: number; beats: number[] } { const e = new Offline(p.sr), v = e.core.floats(e.core.x.ch_tempo(e.put('a', p))); return { bpm: v[0] || 0, beats: [...v.subarray(1)] }; },
  slices(p: Pcm, sens: number, max = 16): number[] { const e = new Offline(p.sr), n = e.put('a', p), k = e.core.x.an_slices(n, sens, max); return [...e.core.floats(k)]; },
  stretch(p: Pcm, ratio: number, semi: number): Pcm { const e = new Offline(p.sr), n = e.put('a', p); e.core.x.an_stretch(n, 90, ratio, semi); return e.get(90, p.sr); },
  loud(p: Pcm): number { const e = new Offline(p.sr); return e.core.x.an_loud(e.put('a', p)); },
  flac(p: Pcm, bits: 16 | 24): Uint8Array { const e = new Offline(p.sr), n = e.put('a', p); return e.core.bytes(e.core.x.an_flac(n, bits)); },
};
