// =============================================================================
// DBV Unreal AI — Tests del botón «Caja negra» del panel de conversación
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================

import { beforeAll, describe, expect, it, vi } from 'vitest';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { createChatPanel } from '../../src/ai/chatPanel.js';
import { APP_TRANSLATIONS } from '../../src/app/translations.js';
import { blackboxRequest } from '../../src/unreal/uefn.js';
import { t } from '../../src/ai/i18nBridge.js';

beforeAll(() => {
  window.DBV_I18N.register(APP_TRANSLATIONS);
  window.DBV_I18N.setLang('es');
});

/** El panel con los callbacks que se le den (el resto no hace falta para pintarse). */
function panelWith(callbacks) {
  const host = document.createElement('div');
  document.body.append(host);
  createChatPanel({ host, callbacks, renderMarkdown: (target, markdown) => (target.textContent = markdown) });
  return { host };
}

describe('botón «Caja negra» (REQ-94)', () => {
  it('sin el callback del host el botón no se ve @spec REQ-94', () => {
    const { host } = panelWith({});
    expect(host.querySelector('.ai-panel__blackbox').classList.contains('hidden')).toBe(true);
  });

  it('el botón abre el desplegable con tres modos y elegir uno lo cierra y avisa @spec REQ-94', () => {
    const onBlackbox = vi.fn();
    const { host } = panelWith({ onBlackbox });
    const menu = host.querySelector('.ai-panel__blackbox-menu');
    const button = host.querySelector('.ai-panel__blackbox-button');
    expect(menu.classList.contains('hidden')).toBe(true);
    button.click();
    expect(menu.classList.contains('hidden')).toBe(false);
    expect(button.getAttribute('aria-expanded')).toBe('true');
    expect([...menu.querySelectorAll('button')].map((b) => b.dataset.mode)).toEqual(['pie', 'attach', 'choose']);
    menu.querySelector('[data-mode="attach"]').click();
    expect(onBlackbox).toHaveBeenCalledWith('attach');
    expect(menu.classList.contains('hidden')).toBe(true);
    expect(button.getAttribute('aria-expanded')).toBe('false');
  });

  it('un clic fuera o Esc cierran el desplegable @spec REQ-94', () => {
    const { host } = panelWith({ onBlackbox: vi.fn() });
    const menu = host.querySelector('.ai-panel__blackbox-menu');
    host.querySelector('.ai-panel__blackbox-button').click();
    document.body.click();
    expect(menu.classList.contains('hidden')).toBe(true);
    host.querySelector('.ai-panel__blackbox-button').click();
    host.querySelector('.ai-panel__blackbox').dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));
    expect(menu.classList.contains('hidden')).toBe(true);
  });

  it('el desplegable usa los colores del tema (claro, oscuro y sepia) y no colores fijos @spec REQ-94', () => {
    const css = readFileSync(resolve(process.cwd(), 'src/styles.css'), 'utf8');
    const block = css.slice(css.indexOf('/* Caja negra (REQ-94)'));
    // Un `var(--surface, #1e2230)` con respaldo oscuro dejó el texto ilegible en el tema sepia (visto por el usuario).
    expect(block).not.toMatch(/var\(--surface|#1e2230|rgba\(255, 255, 255/);
    for (const token of ['--bg-secondary', '--text-primary', '--border', '--bg-tertiary', '--shadow']) expect(block).toContain(`var(${token})`);
  });

  it('los textos existen en es, en y zh-CN para el botón, los modos y las tres peticiones @spec REQ-94', async () => {
    const read = (file) => readFileSync(resolve(process.cwd(), file), 'utf8');
    const keys = ['ai.blackbox', 'ai.blackboxHint', ...['pie', 'attach', 'choose'].flatMap((m) => [`ai.blackbox.${m}`, `ai.blackbox.${m}Hint`])];
    const aiEs = read('src/ai/translations.js');
    const aiZh = read('src/ai/translations.zh.js');
    for (const key of keys) {
      expect(aiEs.split(`'${key}':`).length - 1, `${key} en es y en`).toBe(2);
      expect(aiZh, `${key} en zh`).toContain(`'${key}':`);
    }
    const appEs = read('src/app/translations.js');
    const appZh = read('src/app/translations.zh.js');
    for (const mode of ['pie', 'attach', 'choose']) {
      const key = `'unreal.blackboxPrompt.${mode}':`;
      expect(appEs.split(key).length - 1, `${key} en es y en`).toBe(2);
      expect(appZh, `${key} en zh`).toContain(key);
    }
    // Las peticiones apuntan al flujo con las herramientas reales.
    for (const tool of ['session_plan', 'session_start', 'session_stop', 'session_analyze']) expect(appEs).toContain(tool);
  });
});

describe('caja negra en UEFN (REQ-158)', () => {
  it('sin modos, el botón pide el diagnóstico directamente y no abre el desplegable @spec REQ-158', () => {
    const onBlackbox = vi.fn();
    const { host } = panelWith({ onBlackbox, blackboxDirect: () => true });
    host.querySelector('.ai-panel__blackbox-button').click();
    expect(onBlackbox).toHaveBeenCalledWith('diagnose');
    expect(host.querySelector('.ai-panel__blackbox-menu').classList.contains('hidden')).toBe(true);
  });

  it('su título dice que diagnostica sin grabar, y cambia si cambia la conexión @spec REQ-158', () => {
    let direct = true;
    const { host } = panelWith({ onBlackbox: vi.fn(), blackboxDirect: () => direct });
    const node = host.querySelector('.ai-panel__blackbox-button');
    expect(node.title).toBe(t('ai.blackboxDirectHint'));
    expect(node.hasAttribute('aria-haspopup')).toBe(false);
    direct = false;
    node.dispatchEvent(new Event('focus'));
    expect(node.title).toBe(t('ai.blackboxHint'));
    expect(node.getAttribute('aria-haspopup')).toBe('menu');
  });

  it('en UEFN pide diagnosticar con los logs y el código, sin herramientas de grabación @spec REQ-158', () => {
    const { prompt, label } = blackboxRequest({ uefn: true, mode: 'pie' });
    for (const tool of ['uefn_verse_output', 'uefn_client_log']) expect(prompt).toContain(tool);
    expect(prompt).not.toMatch(/session_/);
    expect(prompt).toMatch(/MEDIDO/);
    expect(prompt).toMatch(/CALCULADO/);
    expect(prompt).toMatch(/Print/);
    expect(label).toContain(window.DBV_I18N.t('uefn.blackboxLabel'));
  });

  it('en Unreal sigue igual: la petición de cada modo con la grabadora @spec REQ-158', () => {
    for (const mode of ['pie', 'attach', 'choose']) {
      const { prompt } = blackboxRequest({ uefn: false, mode });
      expect(prompt).toBe(window.DBV_I18N.t(`unreal.blackboxPrompt.${mode}`));
      expect(prompt).toContain('session_plan');
    }
  });

  it('el prompt de UEFN existe en es, en y zh-CN, sin session_ @spec REQ-158', () => {
    const read = (file) => readFileSync(resolve(process.cwd(), file), 'utf8');
    for (const key of ["'uefn.blackboxPrompt':", "'uefn.blackboxLabel':"]) {
      expect(read('src/app/translations.js').split(key).length - 1).toBe(2);
      expect(read('src/app/translations.zh.js')).toContain(key);
    }
    const zh = read('src/app/translations.zh.js');
    const line = zh.slice(zh.indexOf("'uefn.blackboxPrompt':")).split('\n')[0];
    expect(line).toContain('uefn_verse_output');
    expect(line).not.toMatch(/session_/);
  });
});
