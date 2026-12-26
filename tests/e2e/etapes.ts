import type { Reporter, TestCase, TestResult, TestStep } from '@playwright/test/reporter';
/** Quand un test dépasse son temps, écrit ses dernières actions et leur durée : Playwright ne le dit pas pour la souris et le clavier. */
export default class Etapes implements Reporter {
  onTestEnd(t: TestCase, r: TestResult) { if (r.status === 'timedOut') console.log(`\n[étapes] ${t.title} : ` + flat(r.steps).filter(s => s.category === 'pw:api').slice(-8).map(s => `${s.title} ${s.duration} ms`).join(' | ')); }
}
const flat = (L: TestStep[]): TestStep[] => L.flatMap(s => [s, ...flat(s.steps)]);
