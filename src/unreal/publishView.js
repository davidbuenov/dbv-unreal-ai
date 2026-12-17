// =============================================================================
// DBV Unreal AI — Vista «Preparar publicación» de una isla de UEFN
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
//
// @spec REQ-152, REQ-153, REQ-154, REQ-155, REQ-157
//
// La tarjeta que abre el botón «Preparar publicación» de la vista Proyecto (DESIGN.md, 2026-12-15):
//   · Revisión (REQ-152): primero lo que bloquea; icono y texto, nunca solo color. Con una ventana abierta en UEFN,
//     un aviso y «Reintentar», sin reintentos automáticos. El tamaño se pide aparte y se puede dejar de esperar.
//   · Medidas (REQ-153): la memoria con su barra y la fecha del cálculo; la eficiencia en una tabla. La prueba guiada
//     la empieza la persona con un botón y, mientras dura, un aviso fijo con el tiempo y «Terminar prueba».
//   · Guía (REQ-154): los 8 pasos, uno abierto cada vez, el primero que falta. La app marca la revisión y las medidas.
//   · Ficha (REQ-155): lee `publish/ficha.md` por campos, con un botón de copiar en cada uno, las normas de Epic que la
//     app no puede comprobar y las atribuciones que conoce por la Biblioteca.
//   · «Pedir a la IA»: pone el texto en la conversación sin enviarlo.
// Los motivos de cada comprobación vienen en inglés de Rust (son para la IA): se enseñan como detalle, con `lang`.

import { t } from '../ai/i18nBridge.js';
import { button, el } from '../app/dom.js';
import { attributions, PAGE_FIELDS, PAGE_TEMPLATE, parsePage } from './islandPage.js';
import { createImagesSection } from './publishImagesView.js';
import { applyAutoMarks, autoMarks, emptyGuide, markStep, nextStep, sanitize, stepStates } from './publishGuide.js';

const ORDER = { blocks: 0, warning: 1, unchecked: 2, ok: 3 };
const ICON = { ok: '✓', warning: '!', blocks: '✗', unchecked: '–' };
const STATUS_CLASS = { ok: 'check-ok', warning: 'check-warn', blocks: 'check-fail', unchecked: 'check-off' };
const MIB = 1024 * 1024;
/** Normas de Epic que la app no puede ver en el texto ni en las imágenes (REQ-155). */
const RULES = ['money', 'levels', 'xp', 'epic', 'people', 'weapons', 'blood', 'copy'];

/** Comprobaciones en el orden de la vista: lo que bloquea primero. */
export const sortChecks = (checks) => [...(checks ?? [])].sort((a, b) => (ORDER[a.status] ?? 9) - (ORDER[b.status] ?? 9));

/** «82 MiB de 300» y el porcentaje para la barra. */
export function meter(used, limit) {
  const percent = limit > 0 ? Math.min(100, Math.round((100 * used) / limit)) : 0;
  return { text: t('publish.meter', { used: String(Math.round(used / MIB)), limit: String(Math.round(limit / MIB)) }), percent };
}

/** Un valor del profiler en su unidad: µs en ms, bytes en MiB. */
export function metricValue(value, unit) {
  const text = unit === 'B' ? `${Math.round(value / MIB)} MiB` : /s$/.test(unit ?? '') && unit !== 's' ? `${(value / 1000).toFixed(1)} ms` : String(Math.round(value));
  return text;
}

/** Lo que se pide a la IA para arreglar una comprobación (sin enviarlo). */
export const fixPrompt = (check) => t('publish.askFixPrompt', { title: t(`publish.check.${check.id}`), reason: check.reason, fix: check.fix || '-' });

const fmtTime = (seconds) => `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, '0')}`;

/**
 * La tarjeta de publicación. Se pinta sola y se refresca con cada resultado.
 * @param {{path: string, title: string, versePath?: string}} project
 * @param {{api: object, endpoint: () => object | null, toast: (text: string, kind?: string) => void, askAi: (text: string) => void, openUrl: (url: string) => void, now?: () => number}} deps
 */
export function createPublishPanel(project, deps) {
  const now = deps.now ?? (() => Date.now());
  const node = el('section', { className: 'card stack publish-panel', attrs: { 'aria-label': t('publish.title') } });
  const state = { page: undefined, credits: [], review: null, reviewing: false, size: 'idle', memory: undefined, profile: undefined, profiling: null, pending: false, guide: emptyGuide(), fingerprint: null, versePathOk: false, canShow: false };
  let timer = null;
  const images = createImagesSection(project, deps);

  const endpoint = () => deps.endpoint?.() ?? null;

  async function saveGuide(next) {
    state.guide = next;
    const saved = await deps.api.uefnPublishGuideSave(project.path, next);
    if (!saved.ok) deps.toast(saved.error.message, 'error');
  }

  async function autoMark() {
    if (!state.fingerprint) return;
    const marks = autoMarks(state.review, { memory: Boolean(state.memory), profile: Boolean(state.profile) });
    const next = applyAutoMarks(state.guide, marks, state.fingerprint.key, now());
    if (JSON.stringify(next) !== JSON.stringify(state.guide)) await saveGuide(next);
  }

  async function runReview() {
    const target = endpoint();
    if (!target) return deps.toast(t('publish.notConnected'), 'error');
    state.reviewing = true;
    render();
    const reviewed = await deps.api.uefnPublishReview(target, project.path);
    state.reviewing = false;
    state.review = reviewed.ok ? reviewed.value : null;
    if (!reviewed.ok) deps.toast(reviewed.error.message, 'error');
    await autoMark();
    render();
  }

  async function runSize() {
    const target = endpoint();
    if (!target) return deps.toast(t('publish.notConnected'), 'error');
    state.size = 'running';
    render();
    const fetched = await deps.api.uefnPublishSize(target, project.path, false);
    // Si la persona dejó de esperar, el resultado llega igual y queda guardado para la próxima revisión.
    if (state.size !== 'running') return;
    state.size = 'idle';
    if (!fetched.ok) deps.toast(fetched.error.message, 'error');
    else if (state.review) state.review = { ...state.review, checks: state.review.checks.map((check) => (check.id === 'size' ? fetched.value : check)) };
    render();
  }

  async function loadMeasures() {
    const target = endpoint();
    if (!target) return;
    // «Enséñamelo» solo si esta versión de UEFN tiene ShowObject (44.10, REQ-160).
    const [memory, profile, canShow] = await Promise.all([deps.api.uefnPublishMemoryReport(target), deps.api.uefnPublishProfileReport(target), deps.api.uefnShowObjectAvailable?.(target) ?? { ok: false }]);
    state.memory = memory.ok ? memory.value : null;
    state.profile = profile.ok ? profile.value : null;
    state.canShow = canShow.ok && canShow.value === true;
    await autoMark();
    render();
  }

  async function startTest() {
    const target = endpoint();
    if (!target) return deps.toast(t('publish.notConnected'), 'error');
    const started = await deps.api.uefnPublishRun(target, project.path, 'uefn_publish_profile_start');
    if (!started.ok) return deps.toast(started.error.message, 'error');
    state.profiling = { startedAt: now() };
    render();
  }

  async function finishTest() {
    const target = endpoint();
    if (!target) return deps.toast(t('publish.notConnected'), 'error');
    const stopped = await deps.api.uefnPublishRun(target, project.path, 'uefn_publish_profile_stop');
    state.profiling = null;
    state.pending = false;
    deps.toast(stopped.ok ? t('publish.testDone') : stopped.error.message, stopped.ok ? undefined : 'error');
    await loadMeasures();
  }

  function checkItem(check) {
    const ask = check.status === 'blocks' || check.status === 'warning' ? button(t('publish.askFix'), () => deps.askAi(fixPrompt(check)), 'btn-ghost') : null;
    return el(
      'li',
      { className: 'check' },
      el('span', { className: STATUS_CLASS[check.status] ?? '', text: ICON[check.status] ?? '?', attrs: { 'aria-hidden': 'true' } }),
      el(
        'div',
        { className: 'stack' },
        el('span', {}, el('strong', { text: t(`publish.check.${check.id}`) }), ' · ', el('span', { className: STATUS_CLASS[check.status] ?? '', text: t(`publish.status.${check.status}`) })),
        el('span', { className: 'hint', text: check.reason, attrs: { lang: 'en' } }),
        check.fix && check.status !== 'ok' ? el('span', { className: 'check-fix', text: check.fix, attrs: { lang: 'en' } }) : null,
        ask,
      ),
    );
  }

  function reviewSection() {
    const review = state.review;
    const actions = el('div', { className: 'row' }, button(state.reviewing ? t('publish.reviewing') : review ? t('publish.retry') : t('publish.review'), runReview, 'btn-primary'));
    actions.firstChild.disabled = state.reviewing;
    const size =
      state.size === 'running'
        ? el('div', { className: 'row', attrs: { role: 'status' } }, el('span', { className: 'pill pill--prep', text: t('publish.sizeRunning') }), button(t('publish.stopWaiting'), () => { state.size = 'abandoned'; render(); }, 'btn-ghost'))
        : el('div', { className: 'row' }, button(t('publish.size'), runSize), state.size === 'abandoned' ? el('span', { className: 'hint', text: t('publish.sizeAbandoned') }) : null);
    const body = !review
      ? el('p', { className: 'hint', text: t('publish.reviewIntro') })
      : review.dialogOpen
        ? el('p', { className: 'warning', attrs: { role: 'alert' }, text: t('publish.dialogOpen') })
        : el('div', { className: 'stack' }, el('p', { text: review.summary, attrs: { lang: 'en' } }), el('ul', { className: 'checklist' }, sortChecks(review.checks).map(checkItem)));
    return el('div', { className: 'stack' }, el('h4', { text: t('publish.reviewTitle') }), body, actions, size);
  }

  /** «Enséñamelo»: encuadra el actor en UEFN. Solo mueve la vista del editor. @spec REQ-160 */
  function showButton(group) {
    const show = button(t('publish.showMe'), async () => {
      const shown = await deps.api.uefnShowObject(endpoint(), group.id);
      deps.toast?.(shown.ok ? t('publish.shown', { name: group.name }) : shown.error.message, shown.ok ? 'info' : 'error');
    }, 'btn-ghost');
    show.setAttribute('aria-label', t('publish.showMeLabel', { name: group.name }));
    return show;
  }

  function memorySection() {
    if (state.memory === undefined) return el('p', { className: 'hint', text: t('publish.loading') });
    if (!state.memory) return el('p', { className: 'hint', text: t('publish.noMemory') });
    const m = state.memory;
    const bar = meter(m.peakBytes, m.limitBytes);
    const top = (groups, showable = false) =>
      el('ul', {}, (groups ?? []).slice(0, 3).map((g) => el('li', {}, el('span', { text: `${g.name} · ${Math.round(g.bytes / MIB)} MiB` }), showable && state.canShow && g.id ? showButton(g) : null)));
    return el(
      'div',
      { className: 'stack' },
      el('span', { text: bar.text }),
      el('div', { className: 'progress', attrs: { role: 'progressbar', 'aria-valuenow': String(bar.percent), 'aria-valuemin': '0', 'aria-valuemax': '100', 'aria-label': bar.text } }, el('div', { attrs: { style: `width:${bar.percent}%` } })),
      el('span', { className: 'hint', text: t('publish.calculated', { date: m.resultTime }) }),
      el('div', { className: 'row' }, el('div', {}, el('strong', { text: t('publish.byType') }), top(m.byType)), el('div', {}, el('strong', { text: t('publish.byActor') }), top(m.byActor, true))),
      el('p', { className: 'hint', text: t('publish.actorsOverlap') }),
      button(t('publish.askMemory'), () => deps.askAi(t('publish.askMemoryPrompt')), 'btn-ghost'),
    );
  }

  function profileSection() {
    const running = state.profiling || state.pending;
    const banner = running
      ? el(
          'div',
          { className: 'warning row', attrs: { role: 'status' } },
          el('span', { className: 'publish-timer', text: state.profiling ? t('publish.testRunning', { time: fmtTime(Math.floor((now() - state.profiling.startedAt) / 1000)) }) : t('publish.testPending') }),
          button(t('publish.finishTest'), finishTest, 'btn-primary'),
        )
      : el('div', { className: 'row' }, button(t('publish.startTest'), startTest), el('span', { className: 'hint', text: t('publish.startHint') }));
    const profile = state.profile;
    const table = !profile
      ? el('p', { className: 'hint', text: state.profile === undefined ? t('publish.loading') : t('publish.noProfile') })
      : el(
          'table',
          { className: 'publish-table' },
          el('caption', { text: t('publish.source', { source: profile.source }) }),
          el('thead', {}, el('tr', {}, ['metric', 'median', 'budget', 'worst', 'outside', 'zone'].map((key) => el('th', { text: t(`publish.col.${key}`), attrs: { scope: 'col' } })))),
          el(
            'tbody',
            {},
            profile.metrics.map((m) => {
              const zone = m.hotspots.find((h) => h.exceeds);
              const share = m.values ? ((100 * m.outside) / m.values).toFixed(1) : '0.0';
              return el(
                'tr',
                {},
                el('th', { text: m.label, attrs: { scope: 'row' } }),
                el('td', { text: metricValue(m.median, m.unit) }),
                el('td', { text: m.threshold ? metricValue(m.threshold, m.unit) : '–' }),
                el('td', { text: metricValue(m.worst, m.unit) }),
                el('td', { text: `${m.outside} (${share} %)` }),
                el('td', { text: zone ? `${Math.round(zone.x)}, ${Math.round(zone.y)}, ${Math.round(zone.z)}` : '–' }),
              );
            }),
          ),
        );
    return el('div', { className: 'stack' }, banner, table, el('p', { className: 'hint', text: t('publish.medianNote') }));
  }

  function stepItem(step, index, open) {
    const mark = { done: '✓', repeat: '↻', pending: '○' }[step.state];
    const who = step.auto ? t('publish.byApp') : t('publish.byYou');
    const header = el('span', {}, el('span', { className: step.state === 'done' ? 'check-ok' : step.state === 'repeat' ? 'check-warn' : '', text: `${mark} `, attrs: { 'aria-hidden': 'true' } }), el('strong', { text: `${index + 1}. ${t(`publish.step.${step.id}`)}` }), ' · ', el('span', { className: 'hint', text: step.state === 'repeat' ? t('publish.repeat') : who }));
    if (!open) return el('li', { className: 'publish-step' }, header);
    const verse = step.warning === 'versePath'
      ? el(
          'div',
          { className: 'warning stack', attrs: { role: 'note' } },
          el('span', { text: t('publish.versePathWarning', { path: project.versePath || t('publish.versePathMissing') }) }),
          el('label', { className: 'row' }, el('input', { attrs: { type: 'checkbox', ...(state.versePathOk ? { checked: '' } : {}) }, on: { change: (event) => { state.versePathOk = event.target.checked; render(); } } }), t('publish.versePathConfirm')),
        )
      : null;
    const canMark = !step.auto && (step.warning !== 'versePath' || state.versePathOk);
    const done = step.auto ? null : button(t('publish.markDone'), () => saveGuide(markStep(state.guide, step.id, true, state.fingerprint?.key ?? '', now())).then(render), 'btn-primary');
    if (done) done.disabled = !canMark;
    return el(
      'li',
      { className: 'publish-step publish-step--open', attrs: { 'aria-current': 'step' } },
      header,
      el('p', { text: t(`publish.stepText.${step.id}`) }),
      verse,
      el('div', { className: 'row' }, button(t('publish.openEpic'), () => deps.openUrl(step.link), 'btn-ghost'), done),
    );
  }

  function guideSection() {
    const states = stepStates(state.guide, state.fingerprint?.key ?? '');
    const next = nextStep(states);
    const approximate = state.fingerprint?.approximate ? el('p', { className: 'hint', text: t('publish.approximate') }) : null;
    const done = !next ? el('p', { className: 'check-ok', text: t('publish.allDone') }) : null;
    const undo = states.some((s) => s.state !== 'pending' && !s.auto) ? button(t('publish.resetGuide'), () => saveGuide(emptyGuide()).then(render), 'btn-ghost') : null;
    return el('div', { className: 'stack' }, el('ol', { className: 'publish-steps' }, states.map((step, index) => stepItem(step, index, step === next))), done, approximate, el('p', { className: 'hint', text: t('publish.onlyYou') }), undo);
  }

  async function loadPage() {
    const [page, library] = await Promise.all([deps.api.uefnPublishReadMd(project.path, 'ficha.md'), deps.api.libraryList()]);
    state.page = page.ok && page.value ? parsePage(page.value) : null;
    state.credits = library.ok ? attributions(library.value, project.path) : [];
    render();
  }

  async function copy(text) {
    const copied = await (deps.copy ?? ((value) => navigator.clipboard.writeText(value)))(text).then(() => true, () => false);
    deps.toast(copied ? t('publish.copied') : t('publish.copyFailed'), copied ? undefined : 'error');
  }

  function pageSection() {
    const ask = button(t('publish.askPage'), () => deps.askAi(t('publish.askPagePrompt', { template: PAGE_TEMPLATE })), 'btn-ghost');
    const reread = button(t('publish.reread'), loadPage, 'btn-ghost');
    const rules = el('details', {}, el('summary', { text: t('publish.rulesTitle') }), el('ul', {}, RULES.map((rule) => el('li', { text: t(`publish.rule.${rule}`) }))));
    const credits = el(
      'div',
      { className: 'stack' },
      el('strong', { text: t('publish.creditsTitle') }),
      state.credits.length ? el('ul', {}, state.credits.map((c) => el('li', { text: [c.name, c.seller ? t('publish.creditBy', { seller: c.seller }) : t(`publish.creditProvider`, { provider: c.provider }), c.url].filter(Boolean).join(' · ') }))) : el('p', { className: 'hint', text: t('publish.noCredits') }),
      el('p', { className: 'hint', text: t('publish.creditsMayMiss') }),
    );
    if (state.page === undefined) return el('p', { className: 'hint', text: t('publish.loading') });
    if (!state.page) return el('div', { className: 'stack' }, el('p', { className: 'hint', text: t('publish.noPage') }), el('div', { className: 'row' }, ask, reread), rules, credits);
    const { fields, tags, problems } = state.page;
    const value = (id, lang) => (id === 'tags' ? tags[lang].join(', ') : fields[id][lang]);
    const rows = PAGE_FIELDS.map((id) =>
      el(
        'div',
        { className: 'stack publish-field' },
        el('strong', { text: t(`publish.field.${id}`) }),
        ...['es', 'en'].map((lang) =>
          el('div', { className: 'row' }, el('span', { className: 'badge', text: lang.toUpperCase() }), el('span', { className: 'publish-field__text', text: value(id, lang) || '–', attrs: { lang } }), value(id, lang) ? button(t('publish.copy'), () => copy(value(id, lang)), 'btn-ghost') : null),
        ),
        id === 'genre' ? el('p', { className: 'warning', text: t('publish.genreWarning') }) : null,
      ),
    );
    const issues = problems.length ? el('ul', { className: 'warning' }, problems.map((p) => el('li', { text: t(`publish.page.${p.kind}`, { field: t(`publish.field.${p.field}`), lang: (p.lang ?? '').toUpperCase(), max: '4' }) }))) : null;
    return el('div', { className: 'stack' }, issues, ...rows, el('div', { className: 'row' }, ask, reread), rules, credits);
  }

  function render() {
    node.replaceChildren(
      el('h3', { text: t('publish.title') }),
      el('p', { className: 'hint', text: t('publish.intro') }),
      reviewSection(),
      el('h4', { text: t('publish.memoryTitle') }),
      memorySection(),
      el('h4', { text: t('publish.profileTitle') }),
      profileSection(),
      el('h4', { text: t('publish.pageTitle') }),
      pageSection(),
      el('h4', { text: t('publish.imagesTitle') }),
      images.node,
      el('h4', { text: t('publish.guideTitle') }),
      guideSection(),
    );
  }

  /** El reloj de la prueba: se para solo cuando la tarjeta sale de la vista. */
  function tick() {
    if (!node.isConnected && timer) {
      clearInterval(timer);
      timer = null;
      return;
    }
    const clock = node.querySelector('.publish-timer');
    if (clock && state.profiling) clock.textContent = t('publish.testRunning', { time: fmtTime(Math.floor((now() - state.profiling.startedAt) / 1000)) });
  }

  async function open() {
    render();
    const [guide, fingerprint, pending] = await Promise.all([deps.api.uefnPublishGuideLoad(project.path), deps.api.uefnPublishFingerprint(project.path), deps.api.uefnPublishProfilePending(project.path)]);
    state.guide = sanitize(guide.ok ? guide.value : null);
    state.fingerprint = fingerprint.ok ? fingerprint.value : null;
    state.pending = pending.ok && pending.value === true;
    render();
    timer = setInterval(tick, 1000);
    await Promise.all([runReview(), loadMeasures(), loadPage(), images.load()]);
  }

  return { node, open, state, render };
}
