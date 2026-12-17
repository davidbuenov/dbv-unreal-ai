// =============================================================================
// DBV Unreal AI — Tests: imágenes de la ficha en la vista de publicación
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================

import { afterEach, beforeAll, describe, expect, it, vi } from 'vitest';
import { APP_TRANSLATIONS } from '../../src/app/translations.js';
import { createImagesSection } from '../../src/unreal/publishImagesView.js';

beforeAll(() => {
  window.DBV_I18N.register(APP_TRANSLATIONS);
  window.DBV_I18N.setLang('es');
});
afterEach(() => document.body.replaceChildren());

const ok = (value) => ({ ok: true, value });
const kind = (id, width, height, extra = {}) => ({ id, width, height, maxBytes: 5242880, transparent: false, required: true, unconfirmed: false, logoOver: null, ...extra });
const measured = (file, width, height) => ({ file, width, height, bytes: 1048576, format: 'png', transparent: false });

function report(images = {}) {
  const kinds = [kind('horizontal', 1920, 1080), kind('horizontal-logo', 1920, 1080, { logoOver: 'horizontal' }), kind('logotipo', 1440, 608, { transparent: true })];
  return {
    images: kinds.map((k) => images[k.id] ?? { kind: k, status: 'missing', file: null, problems: [] }),
    unmatched: [{ file: measured('logo_1440x608.png', 1440, 608), reason: 'x', fits: ['logotipo'] }, { file: measured('lateral.png', 1800, 1012), reason: 'x', fits: [] }, { file: measured('casi.png', 1915, 1070), reason: 'x', fits: ['horizontal'] }],
    captures: [measured('capturas/editor-1.png', 3840, 2160)],
  };
}

async function mount(value = report()) {
  const api = {
    uefnPublishImagesCheck: vi.fn(async () => ok({ root: 'D:/Islas/Test/dbv-unreal-ai/publish', report: value })),
    uefnPublishReadMd: vi.fn(async () => ok('- [x] Salida\n- [ ] Puente\n')),
    uefnPublishRun: vi.fn(async () => ok('Saved')),
  };
  const deps = { api, endpoint: () => ({ port: 8000 }), toast: vi.fn(), askAi: vi.fn(), fileUrl: (path) => `asset://${path}` };
  const section = createImagesSection({ path: 'D:/Islas/Test/Test.uefnproject' }, deps);
  document.body.append(section.node);
  await section.load();
  return { section, api, deps };
}

const click = (node, text) => [...node.querySelectorAll('button')].find((b) => b.textContent === text).click();

describe('imágenes de la ficha en la vista (REQ-157)', () => {
  it('lista las tomas, el estado de cada imagen y los ficheros que no encajan, y cita la guía', async () => {
    // @spec REQ-157
    const { section } = await mount();
    const text = section.node.textContent;
    expect(text).toContain('☑Salida');
    expect(text).toContain('☐Puente');
    expect(text).toContain('Logotipo · 1440×608 · Falta');
    expect(text).toContain('logo_1440x608.png · 1440×608 · encaja con Logotipo');
    expect(text).toContain('Nikola Adamovic');
    expect(text).toContain('no enseña la partida');
  });

  it('el recorte tiene la proporción exacta, se mueve con las flechas y guarda con uefn_publish_fit_image', async () => {
    // @spec REQ-157
    const { section, api } = await mount();
    click(section.node, 'Preparar');
    const select = section.node.querySelector('select');
    select.value = 'capturas/editor-1.png';
    select.dispatchEvent(new Event('change'));
    expect(section.state.editing.crop).toEqual({ x: 0, y: 0, width: 3840, height: 2160 });
    const zoom = section.node.querySelector('input[type="range"]');
    zoom.value = '1920';
    zoom.dispatchEvent(new Event('input'));
    expect(section.state.editing.crop).toEqual({ x: 960, y: 540, width: 1920, height: 1080 });
    section.node.querySelector('.crop-box').dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowRight', shiftKey: true }));
    expect(section.state.editing.crop.x).toBe(1152);
    expect(section.node.querySelector('.discover-card').getAttribute('style')).toContain('width:320px');
    click(section.node, 'Guardar');
    await vi.waitFor(() => expect(api.uefnPublishRun).toHaveBeenCalledWith({ port: 8000 }, 'D:/Islas/Test/Test.uefnproject', 'uefn_publish_fit_image', { kind: 'horizontal', source: 'capturas/editor-1.png', crop: { x: 1152, y: 540, width: 1920, height: 1080 } }));
  });

  it('una toma más de un 1 % más pequeña que el destino no se puede usar', async () => {
    // @spec REQ-157
    const { section } = await mount();
    click(section.node, 'Preparar');
    const select = section.node.querySelector('select');
    select.value = 'lateral.png';
    select.dispatchEvent(new Event('change'));
    expect(section.node.querySelector('[role="alert"]').textContent).toContain('como mucho un 1 %');
    expect([...section.node.querySelectorAll('button')].some((b) => b.textContent === 'Guardar')).toBe(false);
    // A una captura de pantalla de 1915×1070 le falta menos de un 1 %: se puede usar.
    select.value = 'casi.png';
    select.dispatchEvent(new Event('change'));
    expect(section.node.querySelector('[role="alert"]')).toBeNull();
    expect([...section.node.querySelectorAll('button')].some((b) => b.textContent === 'Guardar')).toBe(true);
  });

  it('el logotipo pide antes la horizontal y un logotipo correctos; luego se coloca y se guarda', async () => {
    // @spec REQ-157
    const { section } = await mount();
    click(section.node, 'Poner el logotipo');
    expect(section.node.textContent).toContain('Primero prepara «Horizontal»');
    const ready = report({
      horizontal: { kind: kind('horizontal', 1920, 1080), status: 'ok', file: measured('imagenes/horizontal.png', 1920, 1080), problems: [] },
      logotipo: { kind: kind('logotipo', 1440, 608, { transparent: true }), status: 'ok', file: measured('imagenes/logotipo.png', 1440, 608), problems: [] },
    });
    const second = await mount(ready);
    click(second.section.node, 'Poner el logotipo');
    expect(second.section.state.editing.place).toEqual({ x: 480, y: 585, width: 960 });
    second.section.node.querySelector('.logo-box').dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowUp' }));
    expect(second.section.state.editing.place.y).toBe(574);
    click(second.section.node, 'Guardar');
    await vi.waitFor(() => expect(second.api.uefnPublishRun).toHaveBeenCalledWith(expect.anything(), expect.anything(), 'uefn_publish_fit_image', { kind: 'horizontal-logo', logo: { x: 480, y: 574, width: 960 } }));
    expect(second.section.node.textContent).not.toContain('Así se vería en Discover');
  });

  it('pedir la lista de tomas o el logotipo deja el texto en la conversación', async () => {
    // @spec REQ-157
    const { section, deps } = await mount();
    click(section.node, 'Pedir a la IA el logotipo');
    expect(deps.askAi.mock.calls[0][0]).toContain('hazlo solo si acepto');
    click(section.node, 'Pedir a la IA la lista de tomas');
    expect(deps.askAi.mock.calls[1][0]).toContain('capturas.md');
  });
});
