// =============================================================================
// DBV Unreal AI — Tests: vista «Preparar publicación» de una isla de UEFN
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================

import { afterEach, beforeAll, describe, expect, it, vi } from 'vitest';
import { APP_TRANSLATIONS } from '../../src/app/translations.js';
import { createPublishPanel, meter, metricValue, sortChecks } from '../../src/unreal/publishView.js';

beforeAll(() => {
  window.DBV_I18N.register(APP_TRANSLATIONS);
  window.DBV_I18N.setLang('es');
});
afterEach(() => document.body.replaceChildren());

const ok = (value) => ({ ok: true, value });
const check = (id, status) => ({ id, status, reason: `${id} reason`, fix: `${id} fix`, data: {} });
const MIB = 1024 * 1024;

function fakeApi(overrides = {}) {
  return {
    uefnPublishReview: vi.fn(async () => ok({ checks: [check('verse', 'ok'), check('memory', 'warning'), check('experimental', 'blocks'), check('size', 'unchecked')], dialogOpen: false, summary: 'Fix what blocks.' })),
    uefnPublishSize: vi.fn(async () => ok(check('size', 'ok'))),
    uefnPublishMemoryReport: vi.fn(async () => ok({ peakBytes: 82 * MIB, limitBytes: 300 * MIB, resultTime: '2026-12-16T21:24:16Z', byType: [{ name: 'Static Mesh', bytes: 16 * MIB }], byActor: [{ name: 'Island_VFX', bytes: 23 * MIB }] })),
    uefnPublishProfileReport: vi.fn(async () => ok({ source: 'Player1', metrics: [{ label: 'Frame Time', unit: 'µs', median: 11263, worst: 1428298, values: 8744, outside: 3196, threshold: 16667, hotspots: [{ x: -400, y: -200, z: 1600, value: 1428298, exceeds: true }] }] })),
    uefnPublishProfilePending: vi.fn(async () => ok(false)),
    uefnPublishRun: vi.fn(async () => ok('done')),
    uefnPublishGuideLoad: vi.fn(async () => ok(null)),
    uefnPublishGuideSave: vi.fn(async () => ok(null)),
    uefnPublishFingerprint: vi.fn(async () => ok({ key: 'files:1', approximate: true })),
    uefnPublishImagesCheck: vi.fn(async () => ok({ root: 'D:/Islas/Test/dbv-unreal-ai/publish', report: { images: [], unmatched: [], captures: [] } })),
    uefnPublishReadMd: vi.fn(async () => ok('## Título\n### ES\nCumbre\n### EN\nSummit\n## Género\nCarreras\n')),
    libraryList: vi.fn(async () => ok([{ name: 'Rocas', provider: 'fab', output: { sellerName: 'Studio' }, sentTo: [{ project: 'D:/Islas/Test/Test.uefnproject' }] }])),
    ...overrides,
  };
}

async function mount(api = fakeApi(), extra = {}) {
  const deps = { api, endpoint: () => ({ port: 8000, path: '/mcp' }), toast: vi.fn(), askAi: vi.fn(), openUrl: vi.fn(), now: () => 1000, ...extra };
  const panel = createPublishPanel({ path: 'D:/Islas/Test/Test.uefnproject', title: 'Test', versePath: '/creator/Test' }, deps);
  document.body.append(panel.node);
  await panel.open();
  return { panel, deps, api };
}

describe('vista de publicación (REQ-152, REQ-153, REQ-154)', () => {
  it('ordena lo que bloquea primero y escribe medidas legibles', () => {
    // @spec REQ-152
    expect(sortChecks([check('a', 'ok'), check('b', 'unchecked'), check('c', 'blocks'), check('d', 'warning')]).map((c) => c.status)).toEqual(['blocks', 'warning', 'unchecked', 'ok']);
    expect(meter(82 * MIB, 300 * MIB)).toEqual({ text: '82 MiB de 300', percent: 27 });
    expect(metricValue(11263, 'µs')).toBe('11.3 ms');
    expect(metricValue(4265 * MIB, 'B')).toBe('4265 MiB');
  });

  it('al abrir revisa y mide; cada estado lleva icono y texto, nunca solo color', async () => {
    // @spec REQ-152
    const { panel } = await mount();
    const items = [...panel.node.querySelectorAll('.checklist .check')];
    expect(items[0].textContent).toContain('Sin API experimentales');
    expect(items[0].textContent).toContain('Bloquea');
    expect(items.map((i) => i.querySelector('span').textContent)).toEqual(['✗', '!', '–', '✓']);
    expect(panel.node.textContent).toContain('82 MiB de 300');
    expect(panel.node.querySelector('[role="progressbar"]').getAttribute('aria-valuenow')).toBe('27');
    expect(panel.node.querySelector('.publish-table').textContent).toContain('1428.3 ms');
  });

  it('con una ventana abierta en UEFN lo dice y no reintenta solo', async () => {
    // @spec REQ-152
    const api = fakeApi({ uefnPublishReview: vi.fn(async () => ok({ checks: [], dialogOpen: true, summary: '' })) });
    const { panel } = await mount(api);
    expect(panel.node.querySelector('[role="alert"]').textContent).toContain('Cierra la ventana abierta en UEFN');
    expect(api.uefnPublishReview).toHaveBeenCalledTimes(1);
    [...panel.node.querySelectorAll('button')].find((b) => b.textContent === 'Reintentar').click();
    await vi.waitFor(() => expect(api.uefnPublishReview).toHaveBeenCalledTimes(2));
  });

  it('pedir a la IA deja el texto en la conversación con los datos, sin enviarlo', async () => {
    // @spec REQ-152
    const { panel, deps } = await mount();
    [...panel.node.querySelectorAll('button')].find((b) => b.textContent === 'Pedir a la IA que lo arregle').click();
    expect(deps.askAi).toHaveBeenCalledWith(expect.stringContaining('experimental reason'));
    expect(deps.askAi.mock.calls[0][0]).toContain('no cambies nada sin preguntarme');
  });

  it('el tamaño se puede dejar de esperar y el resultado tardío no pisa la vista', async () => {
    // @spec REQ-152
    let finish;
    const api = fakeApi({ uefnPublishSize: vi.fn(() => new Promise((resolve) => { finish = resolve; })) });
    const { panel } = await mount(api);
    const find = (text) => [...panel.node.querySelectorAll('button')].find((b) => b.textContent === text);
    find('Calcular el tamaño del proyecto').click();
    expect(panel.node.querySelector('[role="status"]').textContent).toContain('puede tardar');
    find('Dejar de esperar').click();
    expect(panel.node.textContent).toContain('UEFN puede seguir calculando');
    finish(ok(check('size', 'blocks')));
    await Promise.resolve();
    expect(panel.state.review.checks.find((c) => c.id === 'size').status).toBe('unchecked');
  });

  it('la prueba de eficiencia: aviso fijo con el tiempo y «Terminar prueba»; una pendiente se ofrece terminar', async () => {
    // @spec REQ-153
    let clock = 1000;
    const { panel, api } = await mount(fakeApi(), { now: () => clock });
    const find = (text) => [...panel.node.querySelectorAll('button')].find((b) => b.textContent === text);
    find('Empezar prueba de eficiencia').click();
    await vi.waitFor(() => expect(panel.node.querySelector('.publish-timer')).not.toBeNull());
    clock += 75_000;
    panel.render();
    expect(panel.node.querySelector('.publish-timer').textContent).toContain('1:15');
    find('Terminar prueba').click();
    await vi.waitFor(() => expect(api.uefnPublishRun).toHaveBeenCalledWith(expect.anything(), 'D:/Islas/Test/Test.uefnproject', 'uefn_publish_profile_stop'));
    const pending = await mount(fakeApi({ uefnPublishProfilePending: vi.fn(async () => ok(true)) }));
    expect(pending.panel.node.textContent).toContain('Hay una prueba sin terminar');
  });

  it('una revisión que bloquea desmarca el paso 1 aunque estuviera hecho', async () => {
    // @spec REQ-154
    const guide = { version: 1, steps: { review: { done: true, at: 1, fingerprint: 'files:1' } } };
    const api = fakeApi({ uefnPublishGuideLoad: vi.fn(async () => ok(guide)) });
    await mount(api);
    expect(api.uefnPublishGuideSave.mock.calls.at(-1)[1].steps.review.done).toBe(false);
  });

  it('la ficha se copia por campo, avisa del género y lista las atribuciones', async () => {
    // @spec REQ-155
    const copy = vi.fn(async () => {});
    const { panel, deps } = await mount(fakeApi(), { copy });
    expect(panel.node.textContent).toContain('30 días');
    expect(panel.node.textContent).toContain('Falta «Descripción» en ES');
    expect(panel.node.textContent).toContain('Rocas · de Studio');
    [...panel.node.querySelectorAll('.publish-field button')].find((b) => b.textContent === 'Copiar').click();
    await vi.waitFor(() => expect(copy).toHaveBeenCalledWith('Cumbre'));
    [...panel.node.querySelectorAll('button')].find((b) => b.textContent === 'Pedir a la IA la ficha').click();
    expect(deps.askAi.mock.calls.at(-1)[0]).toContain('## Etiquetas');
  });

  it('sin ficha lo dice y ofrece pedirla a la IA', async () => {
    // @spec REQ-155
    const { panel } = await mount(fakeApi({ uefnPublishReadMd: vi.fn(async () => ok(null)) }));
    expect(panel.node.textContent).toContain('Aún no hay ficha');
  });

  it('la guía marca sola la revisión y las medidas, y abre el primer paso que falta', async () => {
    // @spec REQ-154
    const api = fakeApi({ uefnPublishReview: vi.fn(async () => ok({ checks: [check('verse', 'ok')], dialogOpen: false, summary: '' })) });
    const { panel } = await mount(api);
    const saved = api.uefnPublishGuideSave.mock.calls.at(-1)[1];
    expect(saved.steps.review.done && saved.steps.measure.done).toBe(true);
    const open = panel.node.querySelector('.publish-step--open');
    expect(open.textContent).toContain('3. Subir una versión privada');
    expect(open.textContent).toContain('Lo haces tú');
    expect(panel.node.textContent).toContain('es aproximado');
  });

  it('el paso del Creator Portal avisa de la ruta de Verse permanente y pide confirmarla', async () => {
    // @spec REQ-154
    const guide = { version: 1, steps: Object.fromEntries(['review', 'measure', 'private', 'report', 'account'].map((id) => [id, { done: true, at: 1, fingerprint: 'files:1' }])) };
    const api = fakeApi({ uefnPublishGuideLoad: vi.fn(async () => ok(guide)), uefnPublishReview: vi.fn(async () => ok({ checks: [check('verse', 'ok')], dialogOpen: false, summary: '' })) });
    const { panel } = await mount(api);
    const open = panel.node.querySelector('.publish-step--open');
    expect(open.textContent).toContain('/creator/Test');
    expect(open.textContent).toContain('fija para siempre');
    const done = [...open.querySelectorAll('button')].find((b) => b.textContent === 'Hecho');
    expect(done.disabled).toBe(true);
    open.querySelector('input[type="checkbox"]').click();
    const enabled = [...panel.node.querySelector('.publish-step--open').querySelectorAll('button')].find((b) => b.textContent === 'Hecho');
    expect(enabled.disabled).toBe(false);
  });
});

describe('«Enséñamelo» en la memoria (REQ-160)', () => {
  const actor = { id: '/TestIsland/TestLevel.TestLevel:PersistentLevel.Device_Powerup_VisualEffect_V2_C_UAID_1', name: 'Island_VFX', bytes: 23 * MIB };
  const memory = () => ok({ peakBytes: 82 * MIB, limitBytes: 300 * MIB, resultTime: 'x', byType: [{ id: 'Static Mesh', name: 'Static Mesh', bytes: 16 * MIB }], byActor: [actor] });

  it('con ShowObject, cada actor lleva su botón y encuadra el actor por su ruta @spec REQ-160', async () => {
    const api = fakeApi({ uefnPublishMemoryReport: vi.fn(async () => memory()), uefnShowObjectAvailable: vi.fn(async () => ok(true)), uefnShowObject: vi.fn(async () => ok('Shown')) });
    const { panel, deps } = await mount(api);
    const buttons = [...panel.node.querySelectorAll('button')].filter((b) => b.textContent === 'Enséñamelo');
    // Solo los actores: un tipo de asset no se puede enseñar.
    expect(buttons).toHaveLength(1);
    expect(buttons[0].getAttribute('aria-label')).toBe('Enseñar Island_VFX en UEFN');
    buttons[0].click();
    await new Promise((resolve) => setTimeout(resolve, 0));
    expect(api.uefnShowObject).toHaveBeenCalledWith({ port: 8000, path: '/mcp' }, actor.id);
    expect(deps.toast).toHaveBeenCalledWith('Island_VFX, en el viewport de UEFN.', 'info');
  });

  it('sin ShowObject (UEFN 44.00) el botón no aparece @spec REQ-160', async () => {
    const api = fakeApi({ uefnPublishMemoryReport: vi.fn(async () => memory()), uefnShowObjectAvailable: vi.fn(async () => ok(false)), uefnShowObject: vi.fn() });
    const { panel } = await mount(api);
    expect([...panel.node.querySelectorAll('button')].some((b) => b.textContent === 'Enséñamelo')).toBe(false);
  });
});
